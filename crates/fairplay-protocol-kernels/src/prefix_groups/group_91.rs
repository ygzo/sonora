#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::super::memory::memcmp;

use super::{C2RustUnnamed,prefix_bindings,prefix_clear,prefix_context,prefix_copy,prefix_cursor,prefix_encode,prefix_identifier_tables,prefix_integrity_tables,prefix_r1_tables,prefix_r2_tables,prefix_read_sized,prefix_rom_byte,prefix_write_sized,prefix_zero,prefix_zero_offsets,temari_spc_key_setup_2c1c1b,temari_spc_key_setup_2c1c60,temari_spc_key_setup_2c1ceb,temari_spc_key_setup_2c1d60,temari_spc_key_setup_2c1e97,temari_spc_key_setup_2c1ed0,temari_spc_key_setup_2c2083,temari_spc_key_setup_2c20c0,temari_spc_key_setup_2c219f,temari_spc_key_setup_2c3070,temari_spc_key_setup_2c3135,temari_spc_key_setup_2c3170,temari_spc_key_setup_2c31f4,temari_spc_key_setup_2c3bf0,temari_spc_key_setup_2c3cb4,temari_spc_key_setup_2c3de0,temari_spc_key_setup_2c3e57,temari_spc_key_setup_2c47d0,temari_spc_key_setup_2c489c,temari_spc_key_setup_2c4c01,temari_spc_key_setup_2c4d00,temari_spc_key_setup_2c4d83,temari_spc_key_setup_2c5480,temari_spc_key_setup_2c555f,temari_spc_key_setup_2c5679,temari_spc_key_setup_2c5740,temari_spc_key_setup_2c57c2,temari_spc_key_setup_2c5850,temari_spc_key_setup_2c5b57,temari_spc_key_setup_2c6040,temari_spc_key_setup_2c60ce,temari_spc_key_setup_2c6160,temari_spc_key_setup_2c6170,temari_spc_key_setup_2c61c1,temari_spc_key_setup_2c6339,temari_spc_key_setup_2c6350,temari_spc_key_setup_2c6353,temari_spc_key_setup_2c6382,temari_spc_key_setup_2c63a0,temari_spc_key_setup_2c63a3,temari_spc_key_setup_2c63d3,temari_spc_key_setup_2c63f0,temari_spc_key_setup_2c63f3,temari_spc_key_setup_2c6429,temari_spc_key_setup_2c6440,temari_spc_key_setup_2c6443,temari_spc_key_setup_2c6478,temari_spc_key_setup_2c6490,temari_spc_key_setup_2c6493,temari_spc_key_setup_2c64c2,temari_spc_key_setup_2c64e0,temari_spc_key_setup_2c64e3,temari_spc_key_setup_2c6519,temari_spc_key_setup_2c6530,temari_spc_key_setup_2c6533,temari_spc_key_setup_2c6562,temari_spc_key_setup_2c656d,temari_spc_key_setup_2c6a40,temari_spc_key_setup_2c6abb,temari_spc_key_setup_2c6b40,temari_spc_key_setup_2c6b4f,temari_spc_key_setup_2c6bc1,temari_spc_key_setup_2c6e22,temari_spc_key_setup_2c6e30,temari_spc_key_setup_2c6e33,temari_spc_key_setup_2c6e68,temari_spc_key_setup_2c6e80,temari_spc_key_setup_2c6e83,temari_spc_key_setup_2c6eb8,temari_spc_key_setup_2c6ed0,temari_spc_key_setup_2c6ed3,temari_spc_key_setup_2c6f05,temari_spc_key_setup_2c6f20,temari_spc_key_setup_2c6f23,temari_spc_key_setup_2c6f58,temari_spc_key_setup_2c6f70,temari_spc_key_setup_2c6f73,temari_spc_key_setup_2c6fa8,temari_spc_key_setup_2c6fc0,temari_spc_key_setup_2c6fc3,temari_spc_key_setup_2c6ff5,temari_spc_key_setup_2c7010,temari_spc_key_setup_2c7013,temari_spc_key_setup_2c7044,temari_spc_key_setup_2c704e,temari_spc_key_setup_2c7d00,temari_spc_key_setup_2c7d7d,temari_spc_key_setup_2c7d95,temari_spc_key_setup_2c7ef0,temari_spc_key_setup_2c7efb,temari_spc_key_setup_2c7f48,temari_spc_key_setup_2c7ff7,temari_spc_key_setup_2c8010,temari_spc_key_setup_2c8013,temari_spc_key_setup_2c8049,temari_spc_key_setup_2c8060,temari_spc_key_setup_2c8063,temari_spc_key_setup_2c8099,temari_spc_key_setup_2c80b0,temari_spc_key_setup_2c80b3,temari_spc_key_setup_2c80e4,temari_spc_key_setup_2c8100,temari_spc_key_setup_2c8103,temari_spc_key_setup_2c8139,temari_spc_key_setup_2c8150,temari_spc_key_setup_2c8153,temari_spc_key_setup_2c8184,temari_spc_key_setup_2c81a0,temari_spc_key_setup_2c81a3,temari_spc_key_setup_2c81d4,temari_spc_key_setup_2c81f0,temari_spc_key_setup_2c81f3,temari_spc_key_setup_2c8258,temari_spc_key_setup_2c8262,temari_spc_key_setup_2c8450,temari_spc_key_setup_2c84c9,temari_spc_key_setup_2c94d0,temari_spc_key_setup_2c94d9,temari_spc_key_setup_2c95ae,temari_spc_key_setup_2c9662,temari_spc_key_setup_2c9680,temari_spc_key_setup_2c9682,temari_spc_key_setup_2c96b8,temari_spc_key_setup_2c96d0,temari_spc_key_setup_2c96d2,temari_spc_key_setup_2c96fd,temari_spc_key_setup_2c9710,temari_spc_key_setup_2c9712,temari_spc_key_setup_2c973d,temari_spc_key_setup_2c9750,temari_spc_key_setup_2c9752,temari_spc_key_setup_2c977c,temari_spc_key_setup_2c9790,temari_spc_key_setup_2c9792,temari_spc_key_setup_2c97c5,temari_spc_key_setup_2c97e0,temari_spc_key_setup_2c97e2,temari_spc_key_setup_2c9822,temari_spc_key_setup_2c9840,temari_spc_key_setup_2c9842,temari_spc_key_setup_2c98e8,temari_spc_key_setup_2c98f1,temari_spc_key_setup_2ca040,temari_spc_key_setup_2ca0bb,temari_spc_key_setup_2cae00,temari_spc_key_setup_2cae0f,temari_spc_key_setup_2cae51,temari_spc_key_setup_2caef6,temari_spc_key_setup_2caf10,temari_spc_key_setup_2caf12,temari_spc_key_setup_2caf49,temari_spc_key_setup_2caf60,temari_spc_key_setup_2caf62,temari_spc_key_setup_2caf9d,temari_spc_key_setup_2cafb0,temari_spc_key_setup_2cafb2,temari_spc_key_setup_2cafe1,temari_spc_key_setup_2cb000,temari_spc_key_setup_2cb002,temari_spc_key_setup_2cb02c,temari_spc_key_setup_2cb040,temari_spc_key_setup_2cb042,temari_spc_key_setup_2cb06c,temari_spc_key_setup_2cb080,temari_spc_key_setup_2cb082,temari_spc_key_setup_2cb0ad,temari_spc_key_setup_2cb0c0,temari_spc_key_setup_2cb0c2,temari_spc_key_setup_2cb0f0,temari_spc_key_setup_2cb0f9,temari_spc_key_setup_2cb3a0,temari_spc_key_setup_2cb418,temari_spc_key_setup_2cb500,temari_spc_key_setup_2cb510,temari_spc_key_setup_2cb55e,temari_spc_key_setup_2cb697,temari_spc_key_setup_2cb6b0,temari_spc_key_setup_2cb6b3,temari_spc_key_setup_2cb6e8,temari_spc_key_setup_2cb700,temari_spc_key_setup_2cb703,temari_spc_key_setup_2cb734,temari_spc_key_setup_2cb750,temari_spc_key_setup_2cb753,temari_spc_key_setup_2cb787,temari_spc_key_setup_2cb7a0,temari_spc_key_setup_2cb7a3,temari_spc_key_setup_2cb7d9,temari_spc_key_setup_2cb7f0,temari_spc_key_setup_2cb7f3,temari_spc_key_setup_2cb823,temari_spc_key_setup_2cb840,temari_spc_key_setup_2cb843,temari_spc_key_setup_2cb873,temari_spc_key_setup_2cb890,temari_spc_key_setup_2cb893,temari_spc_key_setup_2cb8c2,temari_spc_key_setup_2cb8cd,temari_spc_key_setup_2cbb20,temari_spc_key_setup_2cbba9,temari_spc_key_setup_2cbc10,temari_spc_key_setup_2cbc20,temari_spc_key_setup_2cbc78,temari_spc_key_setup_2cc07f,temari_spc_key_setup_2cc090,temari_spc_key_setup_2cc094,temari_spc_key_setup_2cc0cb,temari_spc_key_setup_2cc0e0,temari_spc_key_setup_2cc0e3,temari_spc_key_setup_2cc121,temari_spc_key_setup_2cc140,temari_spc_key_setup_2cc143,temari_spc_key_setup_2cc17c,temari_spc_key_setup_2cc190,temari_spc_key_setup_2cc193,temari_spc_key_setup_2cc1cb,temari_spc_key_setup_2cc1e0,temari_spc_key_setup_2cc1e3,temari_spc_key_setup_2cc218,temari_spc_key_setup_2cc230,temari_spc_key_setup_2cc233,temari_spc_key_setup_2cc267,temari_spc_key_setup_2cc280,temari_spc_key_setup_2cc283,temari_spc_key_setup_2cc2b6,temari_spc_key_setup_2cc2be,temari_spc_key_setup_2cd550,temari_spc_key_setup_2cd5cf,temari_spc_key_setup_2cd7e0,temari_spc_key_setup_2cdb4b,temari_spc_key_setup_2ce450,temari_spc_key_setup_2ce4c8,temari_spc_key_setup_2ce5a0,temari_spc_key_setup_2cea23,temari_spc_key_setup_2cf3e0,temari_spc_key_setup_2cf48c,temari_spc_key_setup_2cf590,temari_spc_key_setup_2cfa57,temari_spc_key_setup_2d12c0,temari_spc_key_setup_2d133b,temari_spc_key_setup_2d15b0,temari_spc_key_setup_2d1975,temari_spc_key_setup_2d20f0,temari_spc_key_setup_2d2171,temari_spc_key_setup_2d2220,temari_spc_key_setup_2d2230,temari_spc_key_setup_2d2278,temari_spc_key_setup_2d2326,temari_spc_key_setup_2d2340,temari_spc_key_setup_2d2343,temari_spc_key_setup_2d2373,temari_spc_key_setup_2d2390,temari_spc_key_setup_2d2393,temari_spc_key_setup_2d23c4,temari_spc_key_setup_2d23e0,temari_spc_key_setup_2d23e3,temari_spc_key_setup_2d2414,temari_spc_key_setup_2d2430,temari_spc_key_setup_2d2433,temari_spc_key_setup_2d2463,temari_spc_key_setup_2d2480,temari_spc_key_setup_2d2483,temari_spc_key_setup_2d24b3,temari_spc_key_setup_2d24d0,temari_spc_key_setup_2d24d3,temari_spc_key_setup_2d2504,temari_spc_key_setup_2d2520,temari_spc_key_setup_2d2523,temari_spc_key_setup_2d2553,temari_spc_key_setup_2d255c,temari_spc_key_setup_2d25f0,temari_spc_key_setup_2d2681,temari_spc_key_setup_2d2b80,temari_spc_key_setup_2d3374,temari_spc_key_setup_2d48f0,temari_spc_key_setup_2d4978,temari_spc_key_setup_2d4fb0,temari_spc_key_setup_2d5254,temari_spc_key_setup_2d5bc0,temari_spc_key_setup_2d5c35,temari_spc_key_setup_2d5d50,temari_spc_key_setup_2d5d60,temari_spc_key_setup_2d5dd6,temari_spc_key_setup_2d6075,temari_spc_key_setup_2d6090,temari_spc_key_setup_2d6093,temari_spc_key_setup_2d60d5,temari_spc_key_setup_2d60f0,temari_spc_key_setup_2d60f3,temari_spc_key_setup_2d6125,temari_spc_key_setup_2d6140,temari_spc_key_setup_2d6143,temari_spc_key_setup_2d6184,temari_spc_key_setup_2d61a0,temari_spc_key_setup_2d61a3,temari_spc_key_setup_2d61d4,temari_spc_key_setup_2d61f0,temari_spc_key_setup_2d61f3,temari_spc_key_setup_2d6227,temari_spc_key_setup_2d6240,temari_spc_key_setup_2d6243,temari_spc_key_setup_2d6278,temari_spc_key_setup_2d6290,temari_spc_key_setup_2d6293,temari_spc_key_setup_2d62c3,temari_spc_key_setup_2d62cc,temari_spc_key_setup_2d6f20,temari_spc_key_setup_2d6f96,temari_spc_key_setup_2d70d0,temari_spc_key_setup_2d7401,temari_spc_key_setup_2d79c0,temari_spc_key_setup_2d7b17,temari_spc_key_setup_2d7ba0,temari_spc_key_setup_2d7c1f,temari_spc_key_setup_2d7c80,temari_spc_key_setup_2d8032,temari_spc_key_setup_2d8260,temari_spc_key_setup_2d82e0,temari_spc_key_setup_2d8340,temari_spc_key_setup_2d872e,temari_spc_key_setup_2d8fb0,temari_spc_key_setup_2d9028,temari_spc_key_setup_2d9110,temari_spc_key_setup_2d9626,temari_spc_key_setup_2d9d20,temari_spc_key_setup_2d9d99,temari_spc_key_setup_2d9e60,temari_spc_key_setup_2da3ef,temari_spc_key_setup_2db100,temari_spc_key_setup_2db17f,temari_spc_key_setup_2db2d0,temari_spc_key_setup_2db685,temari_spc_key_setup_2dc210,temari_spc_key_setup_2dc28e,temari_spc_key_setup_2dc3a0,temari_spc_key_setup_2dc82f,temari_spc_key_setup_2dd320,temari_spc_key_setup_2dd396,temari_spc_key_setup_2dd4c0,temari_spc_key_setup_2dd87f,temari_spc_key_setup_2ddcc0,temari_spc_key_setup_2ddd4d,temari_spc_key_setup_2dddd0,temari_spc_key_setup_2de228,temari_spc_key_setup_2de700,temari_spc_key_setup_2de77f,temari_spc_key_setup_2de820,temari_spc_key_setup_2dec71,temari_spc_key_setup_2df480,temari_spc_key_setup_2df4fa,temari_spc_key_setup_2df5d0,temari_spc_key_setup_2df9ee,temari_spc_key_setup_2e0450,temari_spc_key_setup_2e04cb,temari_spc_key_setup_2e05c0,temari_spc_key_setup_2e0ac7,temari_spc_key_setup_2e2240,temari_spc_key_setup_2e22b7,temari_spc_key_setup_2e2530,temari_spc_key_setup_2e2884,temari_spc_key_setup_2e2fd0,temari_spc_key_setup_2e3058,temari_spc_key_setup_2e3100,temari_spc_key_setup_2e3453,temari_spc_key_setup_2e35e0,temari_spc_key_setup_2e3668,temari_spc_key_setup_2e36b0,temari_spc_key_setup_2e3b9a,temari_spc_key_setup_2e51e0,temari_spc_key_setup_2e525b,temari_spc_key_setup_2e54e0,temari_spc_key_setup_2e58a1,temari_spc_key_setup_2e6470,temari_spc_key_setup_2e64e8,temari_spc_key_setup_2e6610,temari_spc_key_setup_2e69dd,temari_spc_key_setup_2e75b0,temari_spc_key_setup_2e762b,temari_spc_key_setup_2e7770,temari_spc_key_setup_2e7ae3,temari_spc_key_setup_2e7e00,temari_spc_key_setup_2e7e7a,temari_spc_key_setup_2e7ee0,temari_spc_key_setup_2e8397,temari_spc_key_setup_2e8da0,temari_spc_key_setup_2e8e1d,temari_spc_key_setup_2e8f40,temari_spc_key_setup_2e9615,temari_spc_key_setup_2ea6f0,temari_spc_key_setup_2ea770,temari_spc_key_setup_2ea940,temari_spc_key_setup_2eacac,temari_spc_key_setup_2ebb40,temari_spc_key_setup_2ebbb9,temari_spc_key_setup_2ebd20,temari_spc_key_setup_2ec188,temari_spc_key_setup_2ec710,temari_spc_key_setup_2ec78c,temari_spc_key_setup_2ec820,temari_spc_key_setup_2ecd05,temari_spc_key_setup_2ee930,temari_spc_key_setup_2ee9ad,temari_spc_key_setup_2eecb0,temari_spc_key_setup_2ef0d8,temari_spc_key_setup_2f1360,temari_spc_key_setup_2f13df,temari_spc_key_setup_2f1760,temari_spc_key_setup_2f1b26,temari_spc_key_setup_2f20b0,temari_spc_key_setup_2f212c,temari_spc_key_setup_2f21b0,temari_spc_key_setup_2f24f6,temari_spc_key_setup_2f2690,temari_spc_key_setup_2f272c,temari_spc_key_setup_2f2770,temari_spc_key_setup_2f27e6,temari_spc_key_setup_2f2820,temari_spc_key_setup_2f2eb7,temari_spc_key_setup_2f4460,temari_spc_key_setup_2f44de,temari_spc_key_setup_2f4720,temari_spc_key_setup_2f4b1b,temari_spc_key_setup_2f56e0,temari_spc_key_setup_2f575a,temari_spc_key_setup_2f5890,temari_spc_key_setup_2f5c7c,temari_spc_key_setup_2f6880,temari_spc_key_setup_2f68fa,temari_spc_key_setup_2f6a50,temari_spc_key_setup_2f6ef4,temari_spc_key_setup_2f7860,temari_spc_key_setup_2f78d9,temari_spc_key_setup_2f7e70,temari_spc_key_setup_2f819a,temari_spc_key_setup_2f83c0,temari_spc_key_setup_2f8437,temari_spc_key_setup_2f8ba0,temari_spc_key_setup_2f8bb0,temari_spc_key_setup_2f8bf7,temari_spc_key_setup_2f8ca9,temari_spc_key_setup_2f8cc0,temari_spc_key_setup_2f8cc3,temari_spc_key_setup_2f8d03,temari_spc_key_setup_2f8d20,temari_spc_key_setup_2f8d23,temari_spc_key_setup_2f8d59,temari_spc_key_setup_2f8d70,temari_spc_key_setup_2f8d73,temari_spc_key_setup_2f8da2,temari_spc_key_setup_2f8dc0,temari_spc_key_setup_2f8dc3,temari_spc_key_setup_2f8df3,temari_spc_key_setup_2f8e10,temari_spc_key_setup_2f8e13,temari_spc_key_setup_2f8e46,temari_spc_key_setup_2f8e60,temari_spc_key_setup_2f8e63,temari_spc_key_setup_2f8e96,temari_spc_key_setup_2f8eb0,temari_spc_key_setup_2f8eb3,temari_spc_key_setup_2f8ee2,temari_spc_key_setup_2f8eed,temari_spc_key_setup_2f8fc0,temari_spc_key_setup_2f903c,temari_spc_key_setup_2f90c0,temari_spc_key_setup_2f90d0,temari_spc_key_setup_2f912b,temari_spc_key_setup_2f92c7,temari_spc_key_setup_2f92e0,temari_spc_key_setup_2f92e3,temari_spc_key_setup_2f9316,temari_spc_key_setup_2f9330,temari_spc_key_setup_2f9333,temari_spc_key_setup_2f9369,temari_spc_key_setup_2f9380,temari_spc_key_setup_2f9383,temari_spc_key_setup_2f93b9,temari_spc_key_setup_2f93d0,temari_spc_key_setup_2f93d3,temari_spc_key_setup_2f9409,temari_spc_key_setup_2f9420,temari_spc_key_setup_2f9423,temari_spc_key_setup_2f9457,temari_spc_key_setup_2f9470,temari_spc_key_setup_2f9473,temari_spc_key_setup_2f94a9,temari_spc_key_setup_2f94c0,temari_spc_key_setup_2f94c3,temari_spc_key_setup_2f94f3,temari_spc_key_setup_2f94fe,temari_spc_key_setup_2f9e70,temari_spc_key_setup_2f9f1d,temari_spc_key_setup_2fe130,temari_spc_key_setup_2fe625,temari_spc_prefix_caller_25e888,temari_spc_prefix_caller_25e9e2,temari_spc_prefix_caller_25ea05,temari_spc_prefix_caller_25eabc,temari_spc_prefix_caller_25eafc,temari_spc_prefix_caller_25eb3a,temari_spc_prefix_caller_25eb71,temari_spc_prefix_caller_25eba4,temari_spc_prefix_caller_25ebd7,temari_spc_prefix_caller_25ec7a,temari_spc_prefix_caller_25ef00,temari_spc_prefix_caller_25eff0,temari_spc_prefix_caller_25f01c,temari_spc_prefix_caller_25f520,temari_spc_prefix_caller_25fc50,temari_spc_prefix_caller_25fca9,temari_spc_prefix_caller_25fcd0,temari_spc_prefix_caller_25fd1b,temari_spc_prefix_caller_25fdbe,temari_spc_prefix_caller_260004,temari_spc_prefix_caller_260027,temari_spc_prefix_caller_260057,temari_spc_prefix_caller_260090,temari_spc_prefix_caller_2600e5,temari_spc_prefix_caller_2602d8,temari_spc_prefix_caller_2605c1,temari_spc_prefix_caller_2608b6,temari_spc_prefix_caller_260bc3,temari_spc_prefix_caller_260efb,temari_spc_prefix_caller_2610d6,temari_spc_prefix_caller_261120,temari_spc_prefix_caller_261157,temari_spc_prefix_caller_261190,temari_spc_prefix_caller_2611f0,temari_spc_prefix_caller_26120a,temari_spc_prefix_caller_261250,temari_spc_prefix_caller_26128e,temari_spc_prefix_caller_2615ab,temari_spc_prefix_caller_2618f3,temari_spc_prefix_caller_261c2b,temari_spc_prefix_caller_261f42,temari_spc_prefix_caller_2620f1,temari_spc_prefix_caller_26213a,temari_spc_prefix_caller_26244c,temari_spc_prefix_caller_26279e,temari_spc_prefix_caller_262882,temari_spc_prefix_caller_2629a0,temari_spc_prefix_caller_262cee,temari_spc_prefix_caller_26303b,temari_spc_prefix_caller_2630a5,temari_spc_prefix_caller_263100,temari_spc_prefix_caller_263156,temari_spc_prefix_caller_263492,temari_spc_prefix_caller_2637e2,temari_spc_prefix_caller_263864,temari_spc_prefix_caller_2638b0,temari_spc_prefix_caller_2638e8,temari_spc_prefix_caller_263c04,temari_spc_prefix_caller_263f21,temari_spc_prefix_caller_264229,temari_spc_prefix_caller_26454b,temari_spc_prefix_caller_264880,temari_spc_prefix_caller_264b74,temari_spc_prefix_caller_264e84,temari_spc_prefix_caller_265163,temari_spc_prefix_caller_265479,temari_spc_prefix_caller_265771,temari_spc_prefix_caller_26583f,temari_spc_prefix_caller_2658c3,temari_spc_prefix_caller_265a79,temari_spc_prefix_caller_547990,temari_spc_prefix_caller_5479bd,temari_spc_prefix_caller_547a33,temari_spc_prefix_caller_547a51,temari_spc_prefix_caller_547ad3,temari_spc_prefix_caller_547b35,temari_spc_prefix_caller_547b49,temari_spc_prefix_caller_547ba8,temari_spc_prefix_caller_dc7d0,temari_spc_prefix_caller_dc818,temari_spc_prefix_caller_dc831,temari_spc_prefix_caller_dc853,temari_spc_prefix_caller_dc8a5,temari_spc_prefix_continuation_2bb69a,temari_spc_prefix_continuation_2bb7a0,temari_spc_prefix_continuation_2bb890,temari_spc_prefix_continuation_2bdd0b,temari_spc_prefix_continuation_2bdd70,temari_spc_prefix_continuation_2bdf2a,temari_spc_prefix_material_2602d8,temari_spc_prefix_material_2610d6,temari_spc_prefix_material_26128e,temari_spc_prefix_material_26213a,temari_spc_prefix_material_262882,temari_spc_prefix_material_2629a0,temari_spc_prefix_material_263100,temari_spc_prefix_material_263156,temari_spc_prefix_material_263864,temari_spc_prefix_material_2638e8,temari_spc_prefix_material_26583f,temari_spc_prefix_material_2658c3,temari_spc_prefix_material_265cdb,temari_spc_prefix_material_265ec9,temari_spc_prefix_material_265f21,temari_spc_prefix_material_265f70,temari_spc_prefix_material_26603c,temari_spc_prefix_material_266061,temari_spc_prefix_material_2660ab,temari_spc_prefix_material_2660f0,temari_spc_prefix_material_26615d,temari_spc_prefix_material_266176,temari_spc_prefix_material_2b9106,temari_spc_prefix_material_2b9277,temari_spc_prefix_material_2b9300,temari_spc_prefix_material_2b9333,temari_spc_prefix_material_2b9370,temari_spc_prefix_material_2b9472,temari_spc_prefix_material_2b9494,temari_spc_prefix_material_2b94e6,temari_spc_prefix_material_2b95b7,temari_spc_prefix_material_2b9606,temari_spc_prefix_material_2b9684,temari_spc_prefix_material_2b96ce,temari_spc_prefix_material_2b9704,temari_spc_prefix_material_2b9750,temari_spc_prefix_material_2b976a,temari_spc_prefix_material_2b97c1,temari_spc_prefix_material_2b9929,temari_spc_prefix_material_2b9959,temari_spc_prefix_material_2b9980,temari_spc_prefix_material_2b99c2,temari_spc_prefix_material_2b99df,temari_spc_prefix_material_2b9a3c,temari_spc_prefix_material_2b9a60,temari_spc_prefix_material_2b9a98,temari_spc_prefix_material_2b9ab2,temari_spc_prefix_material_2ba2ed,temari_spc_prefix_material_2ba30a,temari_spc_prefix_material_2ba345,temari_spc_prefix_material_2ba820,temari_spc_prefix_material_2ba938,temari_spc_prefix_material_2ba984,temari_spc_prefix_material_2ba9b0,temari_spc_prefix_material_2baaab,temari_spc_prefix_material_2baae0,temari_spc_prefix_material_2bac78,temari_spc_prefix_material_2bace0,temari_spc_prefix_material_2bae24,temari_spc_prefix_material_2bae60,temari_spc_prefix_material_2bafaf,temari_spc_prefix_material_2bb040,temari_spc_prefix_material_2bb1b1,temari_spc_prefix_material_2bb1f0,temari_spc_prefix_material_2bb36c,temari_spc_prefix_material_2bb3a0,temari_spc_prefix_material_2bb500,temari_spc_prefix_material_2bb550,temari_spc_prefix_material_4876be,temari_spc_prefix_material_4b8095,temari_spc_prefix_material_4b81a0,temari_spc_prefix_material_4b81fb,temari_spc_prefix_material_4b8250,temari_spc_prefix_material_4b82c0,temari_spc_prefix_material_4b8341,temari_spc_prefix_material_4b8370,temari_spc_prefix_material_4b83c3,temari_spc_prefix_material_4b842a,temari_spc_prefix_material_4b8489,temari_spc_prefix_material_4b84b7,temari_spc_prefix_material_4b8510,temari_spc_prefix_material_4b8581,temari_spc_prefix_material_4b85a0,temari_spc_prefix_material_4b8c09,temari_spc_prefix_material_4b8c23,temari_spc_prefix_material_4bc11b,temari_spc_skr1_cipher_30cff0};
use super::super::memory::{calloc,free,memcpy};

pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
#[inline]
unsafe fn _OSSwapInt16(mut _data: u16) -> u16 {
    return ((_data as i32) << 8 as i32
        | _data as i32 >> 8 as i32) as u16;
}
#[inline]
unsafe fn _OSSwapInt32(mut _data: u32) -> u32 {
    _data = _data.swap_bytes() as u32;
    return _data;
}
#[inline]
unsafe fn _OSSwapInt64(mut _data: u64) -> u64 {
    return _data.swap_bytes();
}
pub(crate) unsafe fn temari_spc_skr1_cipher_321b1b(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: u64 = *p0;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v2 & (4294967295 as u64);
    let mut v29: u64 = v9
        .wrapping_add(18446744073709551304 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30.wrapping_add(v28);
    let mut v32: u64 = prefix_read_sized::<1>(ctx, v31);
    let mut v33: u64 = v17 & (4294967295 as u64);
    let mut v34: u64 = v33 << 1 as u64;
    let mut v35: u64 = v34 ^ (552100430 as u64);
    let mut v36: u64 = v35 & (8577174430 as u64);
    let mut v37: u64 = v33
        ^ (13799003763067491560 as u64);
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709549256 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v38.wrapping_add(v40);
    let mut v42: u64 = v41
        .wrapping_add(16149630035566566676 as u64);
    let mut v43: u64 = v32 & (255 as u64);
    prefix_write_sized::<1>(ctx, v42, v43);
    let mut v45: u32 = v0 as u32;
    let mut v46: u32 = v45 ^ 3554639455u32;
    let mut v47: u32 = v7 as u32;
    let mut v48: u32 = v47.wrapping_mul(11242u32);
    let mut v49: u32 = v48 & 2814311614u32;
    let mut v50: u32 = v46.wrapping_add(753424771u32);
    let mut v51: u32 = v50.wrapping_add(v49);
    let mut v52: u64 = v51 as u64;
    let mut v53: u64 = v52
        .wrapping_mul(2859588109 as u64);
    let mut v54: u64 = v53 >> 44 as u64;
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55.wrapping_mul(4294961144u32);
    let mut v57: u32 = v56.wrapping_add(v51);
    let mut v58: u64 = v57 as u64;
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v60: u64 = v59.wrapping_add(v58);
    let mut v61: u64 = prefix_read_sized::<1>(ctx, v60);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709551016 as u64);
    let mut v63: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v64 & 2110796970u32;
    let mut v66: u64 = v9
        .wrapping_add(18446744073709551056 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = v68.wrapping_sub(v65);
    let mut v70: u32 = v69.wrapping_add(1055398485u32);
    let mut v71: u32 = v70 ^ 1055398485u32;
    let mut v72: u64 = v71 as u64;
    let mut v73: u64 = v72
        ^ (18255341069542612990 as u64);
    let mut v74: u32 = v71 << 1 as u64;
    let mut v75: u32 = v74 & 2942287868u32;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v78: u64 = v77
        .wrapping_add(11693292729354904293 as u64);
    let mut v79: u64 = v78.wrapping_add(v73);
    let mut v80: u64 = v79.wrapping_add(v76);
    let mut v81: u64 = v61 & (255 as u64);
    prefix_write_sized::<1>(ctx, v80, v81);
    let mut v83: u64 = v9
        .wrapping_add(18446744073709551536 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u64 = v84
        .wrapping_add(3232 as u64);
    prefix_write_sized::<1>(ctx, v85, 11 as u64);
    let mut v87: u32 = v25 as u32;
    let mut v88: u32 = v87 & 255u32;
    let mut v89: u32 = v88 ^ 204u32;
    let mut v90: u32 = v89 << 1 as u64;
    let mut v91: u32 = v90 & 262u32;
    let mut v92: u32 = v89.wrapping_add(75932291u32);
    let mut v93: u32 = v92.wrapping_sub(v91);
    let mut v94: u32 = v93 ^ 12984531u32;
    let mut v95: u32 = v94 << 1 as u64;
    let mut v96: u32 = v95 & 134217766u32;
    let mut v97: u32 = v94.wrapping_add(1320353811u32);
    let mut v98: u32 = v97.wrapping_sub(v96);
    let mut v99: u32 = v98 ^ 1257472659u32;
    let mut v100: u32 = v99.wrapping_mul(5621u32);
    let mut v101: u32 = v100 ^ 4286576574u32;
    let mut v102: u32 = v99.wrapping_mul(11242u32);
    let mut v103: u32 = v102 & 2130702204u32;
    let mut v104: u32 = v101.wrapping_add(21487652u32);
    let mut v105: u32 = v104.wrapping_add(v103);
    let mut v106: u64 = v105 as u64;
    let mut v107: u64 = v106
        .wrapping_mul(2859588109 as u64);
    let mut v108: u64 = v107 >> 44 as u64;
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = v109.wrapping_mul(4294961144u32);
    let mut v111: u32 = v110.wrapping_add(v105);
    let mut v112: u64 = v111 as u64;
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v114: u64 = v113
        .wrapping_add(6002 as u64);
    prefix_write_sized::<1>(ctx, v114, 228 as u64);
    let mut v116: u64 = v113.wrapping_add(v112);
    let mut v117: u64 = prefix_read_sized::<1>(ctx, v116);
    let mut v118: u64 = v9
        .wrapping_add(18446744073709551080 as u64);
    let mut v119: u64 = prefix_read_sized::<4>(ctx, v118);
    let mut v120: u64 = v119 & (4294967295 as u64);
    let mut v121: u64 = v120 << 1 as u64;
    let mut v122: u64 = v121 & (6699741038 as u64);
    let mut v123: u64 = v120
        ^ (9214357114303739831 as u64);
    let mut v124: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v125: u64 = v124
        .wrapping_add(2287532610884225836 as u64);
    let mut v126: u64 = v125.wrapping_add(v123);
    let mut v127: u64 = v126.wrapping_add(v122);
    let mut v128: u64 = v117 & (255 as u64);
    prefix_write_sized::<1>(ctx, v127, v128);
    let mut v130: u32 = v13 as u32;
    let mut v131: u32 = v130 ^ 109u32;
    let mut v132: u64 = v131 as u64;
    let mut v133: u32 = v131.wrapping_mul(5621u32);
    let mut v134: u32 = v133 ^ 2146943999u32;
    let mut v135: u32 = v131.wrapping_mul(11242u32);
    let mut v136: u32 = v135 & 3115006u32;
    let mut v137: u32 = v136.wrapping_add(2175684238u32);
    let mut v138: u32 = v137.wrapping_add(v134);
    let mut v139: u64 = v138 as u64;
    let mut v140: u64 = v139
        .wrapping_mul(2859588109 as u64);
    let mut v141: u64 = v140 >> 44 as u64;
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142.wrapping_mul(4294961144u32);
    let mut v144: u32 = v143.wrapping_add(v138);
    let mut v145: u64 = v144 as u64;
    let mut v146: u64 = v9
        .wrapping_add(18446744073709551032 as u64);
    let mut v147: u64 = prefix_read_sized::<8>(ctx, v146);
    let mut v148: u64 = v147 << 1 as u64;
    let mut v149: u64 = v148
        .wrapping_add(32 as u64);
    let mut v150: u64 = v149 & (3384558530 as u64);
    let mut v151: u64 = v147
        .wrapping_add(1692279281 as u64);
    let mut v152: u64 = v151.wrapping_sub(v150);
    let mut v153: u64 = v152 & (4294967295 as u64);
    let mut v154: u64 = v9
        .wrapping_add(18446744073709551088 as u64);
    let mut v155: u64 = prefix_read_sized::<8>(ctx, v154);
    let mut v156: u64 = v155 & (4294967295 as u64);
    let mut v157: u64 = v156
        ^ (15557330111944908703 as u64);
    let mut v158: u64 = v155 & (2146885535 as u64);
    let mut v159: u64 = v158 << 1 as u64;
    let mut v160: u64 = v157.wrapping_add(v159);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v162: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v163: u64 = v160.wrapping_add(v162);
    let mut v164: u8 = ((v163 < v160) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v165: u64 = v162 ^ v160;
    let mut v166: u64 = v165
        ^ (18446744073709551615 as u64);
    let mut v167: u64 = v163 ^ v160;
    let mut v168: u64 = v167 & v166;
    let mut v169: u8 = ((v163 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v170: u8 = v163 as u8;
    let mut v171: u8 = (v170 as u64 >> 4 as u64)
        as u8;
    let mut v172: u8 = v171 ^ v170;
    let mut v173: u8 = (v172 as u64 >> 2 as u64)
        as u8;
    let mut v174: u8 = v173 ^ v172;
    let mut v175: u8 = (v174 as u64 >> 1 as u64)
        as u8;
    let mut v176: u8 = v175 ^ v174;
    let mut v177: u64 = v161.wrapping_add(v145);
    let mut v178: u64 = prefix_read_sized::<1>(ctx, v177);
    let mut v179: u64 = v178 & (255 as u64);
    let mut v180: u64 = v163
        .wrapping_add(14391303686952608580 as u64);
    prefix_write_sized::<1>(ctx, v180, v179);
    *p0 = v179;
    *v1 = v41;
    *v3 = v163;
    *v4 = 14391303686952608580 as u64;
    *v5 = v153;
    *v6 = v158;
    *v8 = v9;
    *v10 = v11;
    *v12 = v132;
    *v14 = v15;
    *v16 = v35;
    *v18 = v19;
    *v20 = 8589934592 as u64;
    *v21 = v147;
    *v22 = v23;
    *v24 = v25;
    let mut v198: u8 = v176 << 2 as u64;
    let mut v199: u8 = v198 & 4u8;
    let mut v200: u8 = v164;
    let mut v201: u8 = v199 | v200;
    let mut v202: u8 = v201 ^ 4u8;
    let mut v203: u64 = v202 as u64;
    let mut v204: u64 = (if v169 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v205: u64 = v163 >> 56 as u64;
    let mut v206: u64 = v205 & (128 as u64);
    let mut v207: u64 = v168 >> 52 as u64;
    let mut v208: u64 = v207 & (2048 as u64);
    let mut v209: u64 = v206 | v204;
    let mut v210: u64 = v209 | v208;
    let mut v211: u64 = v210 | v203;
    *v26 = v211;
    *v27 = 2245 as u64;
    return 3284300 as u64;
}
pub(crate) unsafe fn temari_spc_skr1_cipher_321d4c(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u32 = v5 as u32;
    let mut v29: u32 = v28 ^ 1692279265u32;
    let mut v30: u64 = v8
        .wrapping_add(18446744073709549848 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u32 = v31 as u32;
    let mut v33: u8 = ((v29 < v32) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = (if v33 as i32 != 0 {
        4294967294 as u64
    } else {
        4294967295 as u64
    }) as u64;
    let mut v36: u64 = v35.wrapping_add(v13);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v13.wrapping_add(v34);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(5638 as u64);
    prefix_write_sized::<1>(ctx, v41, 86 as u64);
    let mut v43: u64 = v38 << 32 as u64;
    let mut v44: u64 = (v43 as i64 >> 30 as u64)
        as u64;
    let mut v45: u64 = v44.wrapping_add(v17);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = p1
        .wrapping_add(3283739 as u64);
    let mut v50: u64 = v48.wrapping_add(v49);
    let mut v51: u8 = ((v50 < v48) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v52: u64 = (18446744073706267876 as u64)
        .wrapping_sub(p1);
    let mut v53: u64 = v52 ^ v48;
    let mut v54: u64 = v50 ^ v48;
    let mut v55: u64 = v54 & v53;
    let mut v56: u8 = ((v50 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u8 = v50 as u8;
    let mut v58: u8 = (v57 as u64 >> 4 as u64) as u8;
    let mut v59: u8 = v58 ^ v57;
    let mut v60: u8 = (v59 as u64 >> 2 as u64) as u8;
    let mut v61: u8 = v60 ^ v59;
    let mut v62: u8 = (v61 as u64 >> 1 as u64) as u8;
    let mut v63: u8 = v62 ^ v61;
    let mut v64: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    *p0 = v50;
    *v0 = v1;
    *v2 = v49;
    *v3 = v34;
    *v4 = v5;
    *v6 = v37;
    *v7 = v8;
    *v9 = v10;
    *v11 = v40;
    *v12 = v65;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    let mut v82: u8 = v63 << 2 as u64;
    let mut v83: u8 = v82 & 4u8;
    let mut v84: u8 = v51;
    let mut v85: u8 = v83 | v84;
    let mut v86: u8 = v85 ^ 4u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v50 >> 56 as u64;
    let mut v90: u64 = v89 & (128 as u64);
    let mut v91: u64 = v55 >> 52 as u64;
    let mut v92: u64 = v91 & (2048 as u64);
    let mut v93: u64 = v90 | v88;
    let mut v94: u64 = v93 | v92;
    let mut v95: u64 = v94 | v87;
    *v26 = v95;
    *v27 = 2245 as u64;
    let mut v98: u64 = v50.wrapping_sub(p1);
    return v98;
}
pub(crate) unsafe fn temari_spc_skr1_tail_321d4c(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u32 = v5 as u32;
    let mut v29: u32 = v28 ^ 1692279265u32;
    let mut v30: u64 = v8
        .wrapping_add(18446744073709549848 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u32 = v31 as u32;
    let mut v33: u8 = ((v29 < v32) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = (if v33 as i32 != 0 {
        4294967294 as u64
    } else {
        4294967295 as u64
    }) as u64;
    let mut v36: u64 = v35.wrapping_add(v13);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v13.wrapping_add(v34);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(5638 as u64);
    prefix_write_sized::<1>(ctx, v41, 86 as u64);
    let mut v43: u64 = v38 << 32 as u64;
    let mut v44: u64 = (v43 as i64 >> 30 as u64)
        as u64;
    let mut v45: u64 = v44.wrapping_add(v17);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = p1
        .wrapping_add(3283739 as u64);
    let mut v50: u64 = v48.wrapping_add(v49);
    let mut v51: u8 = ((v50 < v48) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v52: u64 = (18446744073706267876 as u64)
        .wrapping_sub(p1);
    let mut v53: u64 = v52 ^ v48;
    let mut v54: u64 = v50 ^ v48;
    let mut v55: u64 = v54 & v53;
    let mut v56: u8 = ((v50 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u8 = v50 as u8;
    let mut v58: u8 = (v57 as u64 >> 4 as u64) as u8;
    let mut v59: u8 = v58 ^ v57;
    let mut v60: u8 = (v59 as u64 >> 2 as u64) as u8;
    let mut v61: u8 = v60 ^ v59;
    let mut v62: u8 = (v61 as u64 >> 1 as u64) as u8;
    let mut v63: u8 = v62 ^ v61;
    let mut v64: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    *p0 = v50;
    *v0 = v1;
    *v2 = v49;
    *v3 = v34;
    *v4 = v5;
    *v6 = v37;
    *v7 = v8;
    *v9 = v10;
    *v11 = v40;
    *v12 = v65;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    let mut v82: u8 = v63 << 2 as u64;
    let mut v83: u8 = v82 & 4u8;
    let mut v84: u8 = v51;
    let mut v85: u8 = v83 | v84;
    let mut v86: u8 = v85 ^ 4u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v50 >> 56 as u64;
    let mut v90: u64 = v89 & (128 as u64);
    let mut v91: u64 = v55 >> 52 as u64;
    let mut v92: u64 = v91 & (2048 as u64);
    let mut v93: u64 = v90 | v88;
    let mut v94: u64 = v93 | v92;
    let mut v95: u64 = v94 | v87;
    *v26 = v95;
    *v27 = 2245 as u64;
    let mut v98: u64 = v50.wrapping_sub(p1);
    return v98;
}
pub(crate) unsafe fn temari_spc_skr1_tail_321d97(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v8
        .wrapping_add(18446744073709530920 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = prefix_read_sized::<1>(ctx, v28);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709549144 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31
        .wrapping_add(11501889725187965699 as u64);
    let mut v33: u64 = v29 & (255 as u64);
    prefix_write_sized::<1>(ctx, v32, v33);
    let mut v35: u64 = v28.wrapping_add(1 as u64);
    let mut v36: u64 = prefix_read_sized::<1>(ctx, v35);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v38: u64 = v37
        .wrapping_add(11501889725187965700 as u64);
    let mut v39: u64 = v36 & (255 as u64);
    prefix_write_sized::<1>(ctx, v38, v39);
    let mut v41: u64 = v28.wrapping_add(2 as u64);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v44: u64 = v43
        .wrapping_add(11501889725187965701 as u64);
    let mut v45: u64 = v42 & (255 as u64);
    prefix_write_sized::<1>(ctx, v44, v45);
    let mut v47: u64 = v28.wrapping_add(3 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v50: u64 = v49
        .wrapping_add(11501889725187965702 as u64);
    let mut v51: u64 = v48 & (255 as u64);
    prefix_write_sized::<1>(ctx, v50, v51);
    let mut v53: u64 = v28.wrapping_add(4 as u64);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v56: u64 = v55
        .wrapping_add(11501889725187965703 as u64);
    let mut v57: u64 = v54 & (255 as u64);
    prefix_write_sized::<1>(ctx, v56, v57);
    let mut v59: u64 = v28.wrapping_add(5 as u64);
    let mut v60: u64 = prefix_read_sized::<1>(ctx, v59);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v62: u64 = v61
        .wrapping_add(11501889725187965704 as u64);
    let mut v63: u64 = v60 & (255 as u64);
    prefix_write_sized::<1>(ctx, v62, v63);
    let mut v65: u64 = v28.wrapping_add(6 as u64);
    let mut v66: u64 = prefix_read_sized::<1>(ctx, v65);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v68: u64 = v67
        .wrapping_add(11501889725187965705 as u64);
    let mut v69: u64 = v66 & (255 as u64);
    prefix_write_sized::<1>(ctx, v68, v69);
    let mut v71: u64 = v28.wrapping_add(7 as u64);
    let mut v72: u64 = prefix_read_sized::<1>(ctx, v71);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v74: u64 = v73
        .wrapping_add(11501889725187965706 as u64);
    let mut v75: u64 = v72 & (255 as u64);
    prefix_write_sized::<1>(ctx, v74, v75);
    let mut v77: u64 = v28.wrapping_add(8 as u64);
    let mut v78: u64 = prefix_read_sized::<1>(ctx, v77);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v80: u64 = v79
        .wrapping_add(11501889725187965707 as u64);
    let mut v81: u64 = v78 & (255 as u64);
    prefix_write_sized::<1>(ctx, v80, v81);
    let mut v83: u64 = v28.wrapping_add(9 as u64);
    let mut v84: u64 = prefix_read_sized::<1>(ctx, v83);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v86: u64 = v85
        .wrapping_add(11501889725187965708 as u64);
    let mut v87: u64 = v84 & (255 as u64);
    prefix_write_sized::<1>(ctx, v86, v87);
    let mut v89: u64 = v28.wrapping_add(10 as u64);
    let mut v90: u64 = prefix_read_sized::<1>(ctx, v89);
    let mut v91: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v92: u64 = v91
        .wrapping_add(11501889725187965709 as u64);
    let mut v93: u64 = v90 & (255 as u64);
    prefix_write_sized::<1>(ctx, v92, v93);
    let mut v95: u64 = v28.wrapping_add(11 as u64);
    let mut v96: u64 = prefix_read_sized::<1>(ctx, v95);
    let mut v97: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v98: u64 = v97
        .wrapping_add(11501889725187965710 as u64);
    let mut v99: u64 = v96 & (255 as u64);
    prefix_write_sized::<1>(ctx, v98, v99);
    let mut v101: u64 = v28
        .wrapping_add(12 as u64);
    let mut v102: u64 = prefix_read_sized::<1>(ctx, v101);
    let mut v103: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v104: u64 = v103
        .wrapping_add(11501889725187965711 as u64);
    let mut v105: u64 = v102 & (255 as u64);
    prefix_write_sized::<1>(ctx, v104, v105);
    let mut v107: u64 = v28
        .wrapping_add(13 as u64);
    let mut v108: u64 = prefix_read_sized::<1>(ctx, v107);
    let mut v109: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v110: u64 = v109
        .wrapping_add(11501889725187965712 as u64);
    let mut v111: u64 = v108 & (255 as u64);
    prefix_write_sized::<1>(ctx, v110, v111);
    let mut v113: u64 = v28
        .wrapping_add(14 as u64);
    let mut v114: u64 = prefix_read_sized::<1>(ctx, v113);
    let mut v115: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v116: u64 = v115
        .wrapping_add(11501889725187965713 as u64);
    let mut v117: u64 = v114 & (255 as u64);
    prefix_write_sized::<1>(ctx, v116, v117);
    let mut v119: u64 = v28
        .wrapping_add(15 as u64);
    let mut v120: u64 = prefix_read_sized::<1>(ctx, v119);
    let mut v121: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v122: u64 = v121
        .wrapping_add(11501889725187965714 as u64);
    let mut v123: u64 = v120 & (255 as u64);
    prefix_write_sized::<1>(ctx, v122, v123);
    let mut v125: u64 = v6
        .wrapping_add(4294960355 as u64);
    let mut v126: u64 = v125 & (4294967295 as u64);
    let mut v127: u64 = v6 << 32 as u64;
    let mut v128: u64 = (v127 as i64 >> 30 as u64)
        as u64;
    let mut v129: u64 = v17.wrapping_add(v128);
    let mut v130: u64 = prefix_read_sized::<4>(ctx, v129);
    let mut v131: u64 = v130 << 32 as u64;
    let mut v132: u64 = (v131 as i64 >> 32 as u64)
        as u64;
    let mut v133: u64 = p1
        .wrapping_add(3284375 as u64);
    let mut v134: u64 = v133.wrapping_add(v132);
    let mut v135: u64 = v134.wrapping_sub(p1);
    *p0 = 0 as u64;
    *v0 = v1;
    *v2 = v134;
    *v3 = 11501889725187965714 as u64;
    *v4 = 11501889725187965713 as u64;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v126;
    *v14 = v15;
    *v16 = v17;
    *v18 = 244853270 as u64;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = 68 as u64;
    *v26 = 2245 as u64;
    return v135;
}
pub(crate) unsafe fn temari_spc_skr1_tail_321f2f(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: u64 = *p0;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u32 = v0 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v31 ^ 1u32;
    let mut v33: u32 = v30 << 4 as u64;
    let mut v34: u32 = v33 & 4080u32;
    let mut v35: u32 = v32 << 3 as u64;
    let mut v36: u64 = v35 as u64;
    let mut v37: u32 = v32.wrapping_mul(4294967289u32);
    let mut v38: u32 = v15 as u32;
    let mut v39: u32 = v31 << 1 as u64;
    let mut v40: u32 = v34.wrapping_sub(v39);
    let mut v41: u32 = v40.wrapping_add(v37);
    let mut v42: u32 = v41.wrapping_add(v38);
    let mut v43: u64 = v42 as u64;
    let mut v44: u32 = v31.wrapping_add(v38);
    let mut v45: u64 = v44 as i32 as u64;
    let mut v46: u64 = v45 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v19);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(3284783 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v51) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073706266832 as u64)
        .wrapping_sub(p1);
    let mut v55: u64 = v54 ^ v50;
    let mut v56: u64 = v52 ^ v51;
    let mut v57: u64 = v56 & v55;
    let mut v58: u8 = ((v52 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u8 = v52 as u8;
    let mut v60: u8 = (v59 as u64 >> 4 as u64) as u8;
    let mut v61: u8 = v60 ^ v59;
    let mut v62: u8 = (v61 as u64 >> 2 as u64) as u8;
    let mut v63: u8 = v62 ^ v61;
    let mut v64: u8 = (v63 as u64 >> 1 as u64) as u8;
    let mut v65: u8 = v64 ^ v63;
    let mut v66: u64 = v52.wrapping_sub(p1);
    *p0 = v50;
    *v1 = v43;
    *v2 = v52;
    *v3 = v36;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v83: u8 = v65 << 2 as u64;
    let mut v84: u8 = v83 & 4u8;
    let mut v85: u8 = v53;
    let mut v86: u8 = v84 | v85;
    let mut v87: u8 = v86 ^ 4u8;
    let mut v88: u64 = v87 as u64;
    let mut v89: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v90: u64 = v52 >> 56 as u64;
    let mut v91: u64 = v90 & (128 as u64);
    let mut v92: u64 = v57 >> 52 as u64;
    let mut v93: u64 = v92 & (2048 as u64);
    let mut v94: u64 = v91 | v89;
    let mut v95: u64 = v94 | v93;
    let mut v96: u64 = v95 | v88;
    *v28 = v96;
    *v29 = 2245 as u64;
    return v66;
}
pub(crate) unsafe fn temari_spc_skr1_tail_32203e(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v9
        .wrapping_add(18446744073709548528 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u8 = ((v30 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u8 = ((v31 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = (if v31 as i32 != 0 {
        0 as u64
    } else {
        8 as u64
    }) as u64;
    let mut v35: u64 = (if v31 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v36: u64 = v1.wrapping_add(v33);
    let mut v37: u64 = v36.wrapping_add(v34);
    let mut v38: u64 = v37.wrapping_add(v35);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u64 = v31 as u64;
    let mut v41: u64 = v1.wrapping_add(v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 30 as u64)
        as u64;
    let mut v44: u64 = v43.wrapping_add(v19);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 << 32 as u64;
    let mut v47: u64 = (v46 as i64 >> 32 as u64)
        as u64;
    let mut v48: u64 = p1
        .wrapping_add(3285054 as u64);
    let mut v49: u64 = v47.wrapping_add(v48);
    let mut v50: u8 = ((v49 < v48) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v51: u64 = (18446744073706266561 as u64)
        .wrapping_sub(p1);
    let mut v52: u64 = v51 ^ v47;
    let mut v53: u64 = v49 ^ v48;
    let mut v54: u64 = v53 & v52;
    let mut v55: u8 = ((v49 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u8 = v49 as u8;
    let mut v57: u8 = (v56 as u64 >> 4 as u64) as u8;
    let mut v58: u8 = v57 ^ v56;
    let mut v59: u8 = (v58 as u64 >> 2 as u64) as u8;
    let mut v60: u8 = v59 ^ v58;
    let mut v61: u8 = (v60 as u64 >> 1 as u64) as u8;
    let mut v62: u8 = v61 ^ v60;
    *p0 = v30;
    *v0 = v1;
    *v2 = v47;
    *v3 = v49;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v39;
    let mut v79: u8 = v62 << 2 as u64;
    let mut v80: u8 = v79 & 4u8;
    let mut v81: u8 = v50;
    let mut v82: u8 = v80 | v81;
    let mut v83: u8 = v82 ^ 4u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v55 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = v49 >> 56 as u64;
    let mut v87: u64 = v86 & (128 as u64);
    let mut v88: u64 = v54 >> 52 as u64;
    let mut v89: u64 = v88 & (2048 as u64);
    let mut v90: u64 = v87 | v85;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v27 = v92;
    *v28 = 2245 as u64;
    let mut v95: u64 = v49.wrapping_sub(p1);
    return v95;
}
pub(crate) unsafe fn temari_spc_skr1_tail_322072(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: u64 = *p0;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v24
        .wrapping_add(4294967291 as u64);
    let mut v28: u64 = v27 & (4294967295 as u64);
    let mut v29: u32 = v24 as u32;
    let mut v30: u32 = v29.wrapping_add(4294963163u32);
    let mut v31: u64 = v7
        .wrapping_add(18446744073709551112 as u64);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32 ^ 642983026u32;
    let mut v34: u32 = v33.wrapping_mul(549292927u32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = p1
        .wrapping_add(1706507 as u64);
    let mut v37: u32 = 2448u32.wrapping_sub(v34);
    let mut v38: u64 = v37 as u64;
    prefix_write_sized::<4>(ctx, v31, v38);
    let mut v40: u32 = v30 ^ v34;
    let mut v41: u8 = ((v30 == v34) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u8 = v40 as u8;
    let mut v43: u8 = (v42 as u64 >> 4 as u64) as u8;
    let mut v44: u8 = v43 ^ v42;
    let mut v45: u8 = (v44 as u64 >> 2 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 1 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u64 = v40 as u64;
    let mut v50: u64 = v7
        .wrapping_add(18446744073709551128 as u64);
    prefix_write_sized::<4>(ctx, v50, v49);
    let mut v52: u64 = v7
        .wrapping_add(18446744073709551120 as u64);
    prefix_write_sized::<8>(ctx, v52, v0);
    *p0 = v0;
    *v1 = v28;
    *v2 = v49;
    *v3 = v35;
    *v4 = v38;
    *v5 = v31;
    *v6 = v7;
    *v8 = v9;
    *v10 = v36;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v70: u8 = v48 << 2 as u64;
    let mut v71: u8 = v70 & 4u8;
    let mut v72: u8 = v71 ^ 4u8;
    let mut v73: u64 = v72 as u64;
    let mut v74: u64 = (if v41 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v75: u32 = (v40 as u64 >> 24 as u64)
        as u32;
    let mut v76: u32 = v75 & 128u32;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = v74 | v77;
    let mut v79: u64 = v78 | v73;
    *v25 = v79;
    *v26 = 2245 as u64;
    return 3285190 as u64;
}
pub(crate) unsafe fn prefix_execute(
    mut modulus: *const u8,
    mut suffix: *const u8,
    mut r1: *const u8,
    mut r2: *const u8,
    mut integrity: *const u8,
    mut identifier: *const u8,
    mut working: *const u8,
    mut output: *mut u8,
    mut module: u64,
    mut frame: u64,
    mut heap: u64,
    mut seed: u32,
    mut produce_prefix: u32,
    mut logical_iv: *const u8,
) -> i32 {
    let mut current_block: u64;
    if modulus.is_null() || suffix.is_null() || r1.is_null() || r2.is_null()
        || integrity.is_null() || identifier.is_null() || working.is_null()
        || output.is_null()
    {
        return -(1 as i32);
    }
    if *modulus.offset(0 as i32 as isize) as i32
        & 128 as i32 == 0
        || *modulus.offset(255 as i32 as isize) as i32
            & 1 as i32 == 0
    {
        return -(2 as i32);
    }
    if module < 0x100000000 as u64 || module >= 0x800000000000 as u64
        || module & 4095 as u64 != 0 || frame & 15 as u64 != 0
        || heap & 4095 as u64 != 0
    {
        return -(2 as i32);
    }
    if produce_prefix == 4 as u32 && logical_iv.is_null() {
        return -(1 as i32);
    }
    let mut wire112: [u8; 112] = [
        0 as i32 as u8,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut p: *mut prefix_context = calloc(
        1 as usize,
        ::core::mem::size_of::<prefix_context>() as usize,
    ) as *mut prefix_context;
    if p.is_null() {
        return -(3 as i32);
    }
    (*p).module = module;
    (*p).frame = frame;
    (*p).heap = heap;
    let mut status: i32 = 0 as i32;
    let mut i: usize = 0 as usize;
    while i
        < (::core::mem::size_of::<[C2RustUnnamed; 22]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed>() as usize)
    {
        let mut address: u64 = (if prefix_bindings[i as usize].module_location != 0
        {
            module
        } else {
            frame
        })
            .wrapping_add(prefix_bindings[i as usize].offset);
        let mut value: u64 = (if prefix_bindings[i as usize].module_value != 0 {
            module
        } else {
            0 as u64
        })
            .wrapping_add(prefix_bindings[i as usize].value);
        prefix_write_sized::<8>(p, address, value);
        i = i.wrapping_add(1);
    }
    let mut i_0: usize = 0 as usize;
    while i_0
        < (::core::mem::size_of::<[i32; 80]>() as usize)
            .wrapping_div(::core::mem::size_of::<i32>() as usize)
    {
        prefix_write_sized::<1>(p,
            frame.wrapping_add(prefix_zero_offsets[i_0 as usize] as u64),
            0 as u64);
        i_0 = i_0.wrapping_add(1);
    }
    prefix_zero(p, frame.wrapping_sub(0x4e28 as u64), 8 as usize);
    prefix_zero(p, frame.wrapping_sub(0x2e48 as u64), 8 as usize);
    prefix_zero(p, frame.wrapping_sub(0x1fe8 as u64), 4 as usize);
    prefix_zero(p, frame.wrapping_sub(0xf53 as u64), 1 as usize);
    prefix_write_sized::<4>(p, frame.wrapping_sub(0x2068 as u64), 256 as u64);
    prefix_write_sized::<8>(p,
        frame.wrapping_sub(0x2c38 as u64),
        heap.wrapping_add(0x80000 as u64));
    prefix_copy(p, heap.wrapping_add(0x80000 as u64), modulus, 256 as usize);
    let mut cursor: u64 = prefix_cursor(p, frame);
    prefix_write_sized::<8>(p,
        frame.wrapping_sub(0x2400 as u64),
        frame.wrapping_add(cursor).wrapping_sub(0x1e9c0 as u64));
    prefix_write_sized::<8>(p,
        frame.wrapping_sub(0x3008 as u64),
        frame.wrapping_add(cursor).wrapping_sub(0x1e9b0 as u64));
    prefix_write_sized::<8>(p,
        frame.wrapping_sub(0x2ef8 as u64),
        frame.wrapping_add(cursor).wrapping_sub(0x1e990 as u64));
    prefix_write_sized::<8>(p,
        frame.wrapping_sub(0x2c8 as u64),
        cursor
            .wrapping_add(0x110 as u64)
            .wrapping_sub(0xc3c1cff5a6f1ea4b as u64));
    if !logical_iv.is_null() {
        let mut i_1: u32 = 0 as u32;
        while i_1 < 16 as u32 {
            prefix_write_sized::<1>(p,
                frame
                    .wrapping_add(cursor)
                    .wrapping_sub(0x1e9c0 as u64)
                    .wrapping_add(i_1 as u64),
                (*logical_iv.offset(i_1 as isize) as i32
                    ^ 0x32 as i32) as u64);
            i_1 = i_1.wrapping_add(1);
        }
    } else {
        prefix_zero(p, 
            frame.wrapping_add(cursor).wrapping_sub(0x1e9c0 as u64),
            16 as usize,
        );
    }
    prefix_encode(p, 
        heap.wrapping_add(0x90000 as u64),
        r1,
        44 as usize,
        seed,
        &raw const prefix_r1_tables as *const u64,
        -(81 as i32),
        0x67ca96dd430e9ca6 as u64,
    );
    prefix_copy(p, 
        heap.wrapping_add(0xa0000 as u64).wrapping_sub(0x3c as u64),
        suffix,
        32 as usize,
    );
    prefix_write_sized::<4>(p, heap.wrapping_add(0xa0000 as u64), 32 as u64);
    prefix_write_sized::<1>(p,
        heap.wrapping_add(0xa0004 as u64),
        0x73 as u64);
    prefix_write_sized::<8>(p,
        heap.wrapping_add(0xb0000 as u64),
        heap
            .wrapping_add(0x90000 as u64)
            .wrapping_add(0x67ca96dd430e9ca6 as u64));
    prefix_write_sized::<4>(p,
        heap.wrapping_add(0xb0008 as u64),
        0x24ffac88 as u64);
    prefix_write_sized::<4>(p,
        heap.wrapping_add(0xb002c as u64),
        0x4029d044 as u64);
    prefix_write_sized::<4>(p,
        heap.wrapping_add(0xb0040 as u64),
        0x4029d03f as u64);
    prefix_encode(p, 
        heap.wrapping_add(0xb000c as u64),
        r2,
        21 as usize,
        seed,
        &raw const prefix_r2_tables as *const u64,
        13 as i32,
        0 as u64,
    );
    prefix_encode(p, 
        heap.wrapping_add(0xb0030 as u64),
        integrity,
        16 as usize,
        seed,
        &raw const prefix_integrity_tables as *const u64,
        13 as i32,
        0 as u64,
    );
    prefix_write_sized::<8>(p,
        module.wrapping_add(0x695d90 as u64),
        heap.wrapping_add(0xc0000 as u64));
    prefix_write_sized::<4>(p,
        module.wrapping_add(0x695db0 as u64),
        0 as u64);
    prefix_write_sized::<4>(p,
        heap.wrapping_add(0xc0000 as u64),
        seed as u64);
    prefix_write_sized::<8>(p,
        module.wrapping_add(6883392 as u64),
        heap
            .wrapping_add(0xd0000 as u64)
            .wrapping_sub(18446744072170029841 as u64));
    let mut i_2: u32 = 0 as u32;
    while i_2 < 16 as u32 {
        let mut address_0: u64 = frame
            .wrapping_add(cursor)
            .wrapping_sub(0x1e990 as u64)
            .wrapping_add(i_2 as u64);
        let mut x: u32 = (((address_0 ^ seed as u64) & 0x7fffffff as u64)
            as u32)
            .wrapping_mul(0xa57ed9a7 as u32);
        let mut y: u32 = x ^ x >> 16 as i32;
        let mut h: u32 = y.wrapping_mul(0xa57ed9a7 as u32);
        let mut index: u64 = (h >> 20 as i32 & 0xff0 as u32
            | i_2 & 15 as u32) as u64;
        prefix_write_sized::<1>(p,
            address_0,
            (*working.offset(i_2 as isize) as i32
                ^ prefix_rom_byte(p, (627760 as u64).wrapping_add(index))
                    as i32
                ^ (-(89 as i32) as u32).wrapping_mul(y) as u8
                    as i32) as u64);
        i_2 = i_2.wrapping_add(1);
    }
    let mut i_3: u32 = 0 as u32;
    while i_3 < 20 as u32 {
        let mut address_1: u64 = frame
            .wrapping_add(cursor)
            .wrapping_sub(0x1e9b0 as u64)
            .wrapping_add(i_3 as u64);
        let mut x_0: u32 = (address_1 as u32)
            .wrapping_mul(0xa57ed9a7 as u32);
        let mut h_0: u32 = (x_0 ^ x_0 >> 16 as i32)
            .wrapping_mul(0xa57ed9a7 as u32);
        let mut index_0: u32 = h_0 >> 24 as i32;
        let mut mask: u8 = (h_0 ^ (3 as u32).wrapping_mul(index_0)) as u8;
        let mut j: u32 = 0 as u32;
        while j < 3 as u32 {
            mask = (mask as i32
                ^ prefix_rom_byte(p, 
                    prefix_identifier_tables[j as usize]
                        .wrapping_add(index_0 as u64),
                ) as i32) as u8;
            j = j.wrapping_add(1);
        }
        prefix_write_sized::<1>(p,
            address_1,
            (*identifier.offset(i_3 as isize) as i32
                ^ mask as i32) as u64);
        i_3 = i_3.wrapping_add(1);
    }
    let mut regs: [u64; 50] = [
        0 as i32 as u64,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    regs[5 as i32 as usize] = heap
        .wrapping_add(0xa0000 as u64)
        .wrapping_sub(0x71d32c5f9580f554 as u64);
    regs[4 as i32 as usize] = heap
        .wrapping_add(0xb0000 as u64)
        .wrapping_sub(0x6f79466dab33c920 as u64);
    regs[6 as i32 as usize] = frame;
    regs[7 as i32 as usize] = frame.wrapping_sub(0x1ea50 as u64);
    regs[9 as i32 as usize] = (8 as u64)
        .wrapping_add(0xf8c as u64)
        .wrapping_add(3 as u64)
        .wrapping_add(10 as u64) as u32 as u64;
    let mut pc: u64 = 0x25e888 as u64;
    let mut executed: u64 = 0 as u64;
    let mut steps: u32 = 0 as u32;
    loop {
        if !(executed < 46757 as u64 && (*p).error == 0
            && {
                let fresh0 = steps;
                steps = steps.wrapping_add(1);
                fresh0 < 10000 as u32
            })
        {
            current_block = 9350489878244555550;
            break;
        }
        match pc {
            903120 => {
                executed = executed.wrapping_add(21 as u64);
                pc = temari_spc_prefix_caller_dc7d0(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            903192 => {
                executed = executed.wrapping_add(6 as u64);
                pc = temari_spc_prefix_caller_dc818(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            903217 => {
                executed = executed.wrapping_add(8 as u64);
                pc = temari_spc_prefix_caller_dc831(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            903251 => {
                executed = executed.wrapping_add(6 as u64);
                pc = temari_spc_prefix_caller_dc853(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            903333 => {
                executed = executed.wrapping_add(7 as u64);
                pc = temari_spc_prefix_caller_dc8a5(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2484360 => {
                executed = executed.wrapping_add(53 as u64);
                pc = temari_spc_prefix_caller_25e888(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2484706 => {
                executed = executed.wrapping_add(8 as u64);
                pc = temari_spc_prefix_caller_25e9e2(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2484741 => {
                executed = executed.wrapping_add(30 as u64);
                pc = temari_spc_prefix_caller_25ea05(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2484924 => {
                executed = executed.wrapping_add(10 as u64);
                pc = temari_spc_prefix_caller_25eabc(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2484988 => {
                executed = executed.wrapping_add(11 as u64);
                pc = temari_spc_prefix_caller_25eafc(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2485050 => {
                executed = executed.wrapping_add(9 as u64);
                pc = temari_spc_prefix_caller_25eb3a(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2485105 => {
                executed = executed.wrapping_add(8 as u64);
                pc = temari_spc_prefix_caller_25eb71(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2485156 => {
                executed = executed.wrapping_add(8 as u64);
                pc = temari_spc_prefix_caller_25eba4(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2485207 => {
                executed = executed.wrapping_add(38 as u64);
                pc = temari_spc_prefix_caller_25ebd7(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2485370 => {
                executed = executed.wrapping_add(106 as u64);
                pc = temari_spc_prefix_caller_25ec7a(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2486016 => {
                executed = executed.wrapping_add(40 as u64);
                pc = temari_spc_prefix_caller_25ef00(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2486256 => {
                executed = executed.wrapping_add(9 as u64);
                pc = temari_spc_prefix_caller_25eff0(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2486300 => {
                executed = executed.wrapping_add(42 as u64);
                pc = temari_spc_prefix_caller_25f01c(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2487584 => {
                executed = executed.wrapping_add(48 as u64);
                pc = temari_spc_prefix_caller_25f520(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2489424 => {
                executed = executed.wrapping_add(22 as u64);
                pc = temari_spc_prefix_caller_25fc50(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2489513 => {
                executed = executed.wrapping_add(8 as u64);
                pc = temari_spc_prefix_caller_25fca9(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2489552 => {
                executed = executed.wrapping_add(21 as u64);
                pc = temari_spc_prefix_caller_25fcd0(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2489627 => {
                executed = executed.wrapping_add(7 as u64);
                pc = temari_spc_prefix_caller_25fd1b(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2489790 => {
                executed = executed.wrapping_add(141 as u64);
                pc = temari_spc_prefix_caller_25fdbe(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2490372 => {
                executed = executed.wrapping_add(8 as u64);
                pc = temari_spc_prefix_caller_260004(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2490407 => {
                executed = executed.wrapping_add(15 as u64);
                pc = temari_spc_prefix_caller_260027(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2490455 => {
                executed = executed.wrapping_add(11 as u64);
                pc = temari_spc_prefix_caller_260057(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2490512 => {
                executed = executed.wrapping_add(21 as u64);
                pc = temari_spc_prefix_caller_260090(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2490597 => {
                executed = executed.wrapping_add(93 as u64);
                pc = temari_spc_prefix_caller_2600e5(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2491096 => {
                executed = executed.wrapping_add(190 as u64);
                pc = temari_spc_prefix_caller_2602d8(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2491841 => {
                executed = executed.wrapping_add(188 as u64);
                pc = temari_spc_prefix_caller_2605c1(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2492598 => {
                executed = executed.wrapping_add(186 as u64);
                pc = temari_spc_prefix_caller_2608b6(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2493379 => {
                executed = executed.wrapping_add(191 as u64);
                pc = temari_spc_prefix_caller_260bc3(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2494203 => {
                executed = executed.wrapping_add(109 as u64);
                pc = temari_spc_prefix_caller_260efb(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2494678 => {
                executed = executed.wrapping_add(14 as u64);
                pc = temari_spc_prefix_caller_2610d6(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2494752 => {
                executed = executed.wrapping_add(13 as u64);
                pc = temari_spc_prefix_caller_261120(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2494807 => {
                executed = executed.wrapping_add(13 as u64);
                pc = temari_spc_prefix_caller_261157(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2494864 => {
                executed = executed.wrapping_add(28 as u64);
                pc = temari_spc_prefix_caller_261190(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2494960 => {
                executed = executed.wrapping_add(6 as u64);
                pc = temari_spc_prefix_caller_2611f0(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2494986 => {
                executed = executed.wrapping_add(9 as u64);
                pc = temari_spc_prefix_caller_26120a(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2495056 => {
                executed = executed.wrapping_add(14 as u64);
                pc = temari_spc_prefix_caller_261250(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2495118 => {
                executed = executed.wrapping_add(194 as u64);
                pc = temari_spc_prefix_caller_26128e(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2495915 => {
                executed = executed.wrapping_add(193 as u64);
                pc = temari_spc_prefix_caller_2615ab(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2496755 => {
                executed = executed.wrapping_add(192 as u64);
                pc = temari_spc_prefix_caller_2618f3(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2497579 => {
                executed = executed.wrapping_add(192 as u64);
                pc = temari_spc_prefix_caller_261c2b(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2498370 => {
                executed = executed.wrapping_add(90 as u64);
                pc = temari_spc_prefix_caller_261f42(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2498801 => {
                executed = executed.wrapping_add(15 as u64);
                pc = temari_spc_prefix_caller_2620f1(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2498874 => {
                executed = executed.wrapping_add(192 as u64);
                pc = temari_spc_prefix_caller_26213a(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2499660 => {
                executed = executed.wrapping_add(191 as u64);
                pc = temari_spc_prefix_caller_26244c(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2500510 => {
                executed = executed.wrapping_add(53 as u64);
                pc = temari_spc_prefix_caller_26279e(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2500738 => {
                executed = executed.wrapping_add(19 as u64);
                pc = temari_spc_prefix_caller_262882(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2501024 => {
                executed = executed.wrapping_add(194 as u64);
                pc = temari_spc_prefix_caller_2629a0(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2501870 => {
                executed = executed.wrapping_add(197 as u64);
                pc = temari_spc_prefix_caller_262cee(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2502715 => {
                executed = executed.wrapping_add(27 as u64);
                pc = temari_spc_prefix_caller_26303b(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2502821 => {
                executed = executed.wrapping_add(18 as u64);
                pc = temari_spc_prefix_caller_2630a5(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2502912 => {
                executed = executed.wrapping_add(18 as u64);
                pc = temari_spc_prefix_caller_263100(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2502998 => {
                executed = executed.wrapping_add(193 as u64);
                pc = temari_spc_prefix_caller_263156(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2503826 => {
                executed = executed.wrapping_add(193 as u64);
                pc = temari_spc_prefix_caller_263492(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2504674 => {
                executed = executed.wrapping_add(28 as u64);
                pc = temari_spc_prefix_caller_2637e2(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2504804 => {
                executed = executed.wrapping_add(14 as u64);
                pc = temari_spc_prefix_caller_263864(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2504880 => {
                executed = executed.wrapping_add(13 as u64);
                pc = temari_spc_prefix_caller_2638b0(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2504936 => {
                executed = executed.wrapping_add(188 as u64);
                pc = temari_spc_prefix_caller_2638e8(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2505732 => {
                executed = executed.wrapping_add(189 as u64);
                pc = temari_spc_prefix_caller_263c04(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2506529 => {
                executed = executed.wrapping_add(188 as u64);
                pc = temari_spc_prefix_caller_263f21(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2507305 => {
                executed = executed.wrapping_add(186 as u64);
                pc = temari_spc_prefix_caller_264229(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2508107 => {
                executed = executed.wrapping_add(190 as u64);
                pc = temari_spc_prefix_caller_26454b(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2508928 => {
                executed = executed.wrapping_add(188 as u64);
                pc = temari_spc_prefix_caller_264880(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2509684 => {
                executed = executed.wrapping_add(189 as u64);
                pc = temari_spc_prefix_caller_264b74(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2510468 => {
                executed = executed.wrapping_add(188 as u64);
                pc = temari_spc_prefix_caller_264e84(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2511203 => {
                executed = executed.wrapping_add(188 as u64);
                pc = temari_spc_prefix_caller_265163(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2511993 => {
                executed = executed.wrapping_add(189 as u64);
                pc = temari_spc_prefix_caller_265479(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2512753 => {
                executed = executed.wrapping_add(50 as u64);
                pc = temari_spc_prefix_caller_265771(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2512959 => {
                executed = executed.wrapping_add(13 as u64);
                pc = temari_spc_prefix_caller_26583f(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2513091 => {
                executed = executed.wrapping_add(103 as u64);
                pc = temari_spc_prefix_caller_2658c3(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            2513529 => {
                executed = executed.wrapping_add(12 as u64);
                pc = temari_spc_prefix_caller_265a79(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            5536144 => {
                executed = executed.wrapping_add(6 as u64);
                pc = temari_spc_prefix_caller_547990(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            5536189 => {
                executed = executed.wrapping_add(7 as u64);
                pc = temari_spc_prefix_caller_5479bd(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            5536307 => {
                executed = executed.wrapping_add(8 as u64);
                pc = temari_spc_prefix_caller_547a33(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            5536337 => {
                executed = executed.wrapping_add(5 as u64);
                pc = temari_spc_prefix_caller_547a51(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            5536467 => {
                executed = executed.wrapping_add(28 as u64);
                pc = temari_spc_prefix_caller_547ad3(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            5536565 => {
                executed = executed.wrapping_add(6 as u64);
                pc = temari_spc_prefix_caller_547b35(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            5536585 => {
                executed = executed.wrapping_add(5 as u64);
                pc = temari_spc_prefix_caller_547b49(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            5536680 => {
                executed = executed.wrapping_add(2 as u64);
                pc = temari_spc_prefix_caller_547ba8(p, 
                    &raw mut regs as *mut u64,
                    module,
                    heap.wrapping_add(0xd0000 as u64),
                    0 as u64,
                    0 as u64,
                    0 as u64,
                    0 as u64,
                );
            }
            _ => {
                status = -(4 as i32);
                current_block = 3567786063977906875;
                break;
            }
        }
    }
    match current_block {
        9350489878244555550 => {
            if (*p).error != 0 || executed != 46757 as u64
                || pc != 0x2602d8 as u64
                || (*p).allocated != 6 as u32
            {
                status = -(5 as i32);
            } else {
                steps = 0 as u32;
                loop {
                    if !(pc != 0x2bb69a as u64 && (*p).error == 0
                        && {
                            let fresh1 = steps;
                            steps = steps.wrapping_add(1);
                            fresh1 < 10000 as u32
                        })
                    {
                        current_block = 8908997477529661405;
                        break;
                    }
                    match pc {
                        2491096 => {
                            pc = temari_spc_prefix_material_2602d8(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2494678 => {
                            pc = temari_spc_prefix_material_2610d6(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2495118 => {
                            pc = temari_spc_prefix_material_26128e(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2498874 => {
                            pc = temari_spc_prefix_material_26213a(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2500738 => {
                            pc = temari_spc_prefix_material_262882(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2501024 => {
                            pc = temari_spc_prefix_material_2629a0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2502912 => {
                            pc = temari_spc_prefix_material_263100(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2502998 => {
                            pc = temari_spc_prefix_material_263156(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2504804 => {
                            pc = temari_spc_prefix_material_263864(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2504936 => {
                            pc = temari_spc_prefix_material_2638e8(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2512959 => {
                            pc = temari_spc_prefix_material_26583f(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2513091 => {
                            pc = temari_spc_prefix_material_2658c3(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2514139 => {
                            pc = temari_spc_prefix_material_265cdb(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2514633 => {
                            pc = temari_spc_prefix_material_265ec9(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2514721 => {
                            pc = temari_spc_prefix_material_265f21(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2514800 => {
                            pc = temari_spc_prefix_material_265f70(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2515004 => {
                            pc = temari_spc_prefix_material_26603c(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2515041 => {
                            pc = temari_spc_prefix_material_266061(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2515115 => {
                            pc = temari_spc_prefix_material_2660ab(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2515184 => {
                            pc = temari_spc_prefix_material_2660f0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2515293 => {
                            pc = temari_spc_prefix_material_26615d(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2515318 => {
                            pc = temari_spc_prefix_material_266176(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2855174 => {
                            pc = temari_spc_prefix_material_2b9106(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2855543 => {
                            pc = temari_spc_prefix_material_2b9277(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2855680 => {
                            pc = temari_spc_prefix_material_2b9300(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2855731 => {
                            pc = temari_spc_prefix_material_2b9333(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2855792 => {
                            pc = temari_spc_prefix_material_2b9370(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856050 => {
                            pc = temari_spc_prefix_material_2b9472(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856084 => {
                            pc = temari_spc_prefix_material_2b9494(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856166 => {
                            pc = temari_spc_prefix_material_2b94e6(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856375 => {
                            pc = temari_spc_prefix_material_2b95b7(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856454 => {
                            pc = temari_spc_prefix_material_2b9606(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856580 => {
                            pc = temari_spc_prefix_material_2b9684(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856654 => {
                            pc = temari_spc_prefix_material_2b96ce(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856708 => {
                            pc = temari_spc_prefix_material_2b9704(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856784 => {
                            pc = temari_spc_prefix_material_2b9750(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856810 => {
                            pc = temari_spc_prefix_material_2b976a(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2856897 => {
                            pc = temari_spc_prefix_material_2b97c1(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857257 => {
                            pc = temari_spc_prefix_material_2b9929(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857305 => {
                            pc = temari_spc_prefix_material_2b9959(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857344 => {
                            pc = temari_spc_prefix_material_2b9980(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857410 => {
                            pc = temari_spc_prefix_material_2b99c2(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857439 => {
                            pc = temari_spc_prefix_material_2b99df(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857532 => {
                            pc = temari_spc_prefix_material_2b9a3c(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857568 => {
                            pc = temari_spc_prefix_material_2b9a60(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857624 => {
                            pc = temari_spc_prefix_material_2b9a98(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2857650 => {
                            pc = temari_spc_prefix_material_2b9ab2(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2859757 => {
                            pc = temari_spc_prefix_material_2ba2ed(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2859786 => {
                            pc = temari_spc_prefix_material_2ba30a(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2859845 => {
                            pc = temari_spc_prefix_material_2ba345(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2861088 => {
                            pc = temari_spc_prefix_material_2ba820(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2861368 => {
                            pc = temari_spc_prefix_material_2ba938(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2861444 => {
                            pc = temari_spc_prefix_material_2ba984(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2861488 => {
                            pc = temari_spc_prefix_material_2ba9b0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2861739 => {
                            pc = temari_spc_prefix_material_2baaab(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2861792 => {
                            pc = temari_spc_prefix_material_2baae0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2862200 => {
                            pc = temari_spc_prefix_material_2bac78(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2862304 => {
                            pc = temari_spc_prefix_material_2bace0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2862628 => {
                            pc = temari_spc_prefix_material_2bae24(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2862688 => {
                            pc = temari_spc_prefix_material_2bae60(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2863023 => {
                            pc = temari_spc_prefix_material_2bafaf(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2863168 => {
                            pc = temari_spc_prefix_material_2bb040(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2863537 => {
                            pc = temari_spc_prefix_material_2bb1b1(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2863600 => {
                            pc = temari_spc_prefix_material_2bb1f0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2863980 => {
                            pc = temari_spc_prefix_material_2bb36c(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2864032 => {
                            pc = temari_spc_prefix_material_2bb3a0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2864384 => {
                            pc = temari_spc_prefix_material_2bb500(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        2864464 => {
                            pc = temari_spc_prefix_material_2bb550(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4748990 => {
                            pc = temari_spc_prefix_material_4876be(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4948117 => {
                            pc = temari_spc_prefix_material_4b8095(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4948384 => {
                            pc = temari_spc_prefix_material_4b81a0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4948475 => {
                            pc = temari_spc_prefix_material_4b81fb(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4948560 => {
                            pc = temari_spc_prefix_material_4b8250(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4948672 => {
                            pc = temari_spc_prefix_material_4b82c0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4948801 => {
                            pc = temari_spc_prefix_material_4b8341(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4949408 => {
                            pc = temari_spc_prefix_material_4b85a0(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4951049 => {
                            pc = temari_spc_prefix_material_4b8c09(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4951075 => {
                            pc = temari_spc_prefix_material_4b8c23(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4964635 => {
                            pc = temari_spc_prefix_material_4bc11b(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4948848 => {
                            pc = temari_spc_prefix_material_4b8370(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4948931 => {
                            pc = temari_spc_prefix_material_4b83c3(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4949034 => {
                            pc = temari_spc_prefix_material_4b842a(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4949129 => {
                            pc = temari_spc_prefix_material_4b8489(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4949175 => {
                            pc = temari_spc_prefix_material_4b84b7(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4949264 => {
                            pc = temari_spc_prefix_material_4b8510(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        4949377 => {
                            pc = temari_spc_prefix_material_4b8581(p, 
                                &raw mut regs as *mut u64,
                                module,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                                0 as u64,
                            );
                        }
                        _ => {
                            status = -(6 as i32);
                            current_block = 3567786063977906875;
                            break;
                        }
                    }
                }
                match current_block {
                    3567786063977906875 => {}
                    _ => {
                        if (*p).error != 0 || pc != 0x2bb69a as u64 {
                            status = -(7 as i32);
                        } else {
                            let mut i_4: u32 = 0 as u32;
                            loop {
                                if !(i_4 < 128 as u32) {
                                    current_block = 8954399786996244317;
                                    break;
                                }
                                if (*p).output_written[i_4 as usize] == 0
                                    || (*p)
                                        .heap_known[(0x20000 as i32
                                        as u32)
                                        .wrapping_add(i_4) as usize] == 0
                                {
                                    status = -(8 as i32);
                                    current_block = 3567786063977906875;
                                    break;
                                } else {
                                    i_4 = i_4.wrapping_add(1);
                                }
                            }
                            match current_block {
                                3567786063977906875 => {}
                                _ => {
                                    if produce_prefix != 0 {
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709540464 as u64),
                                            module.wrapping_add(105744 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709540480 as u64),
                                            module.wrapping_add(285376 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709540488 as u64),
                                            module.wrapping_add(633648 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709540496 as u64),
                                            module.wrapping_add(695984 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709540512 as u64),
                                            module.wrapping_add(288528 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709540520 as u64),
                                            module.wrapping_add(661152 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709540536 as u64),
                                            module.wrapping_add(167456 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709540544 as u64),
                                            module.wrapping_add(551024 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709542904 as u64),
                                            module.wrapping_add(406288 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709546584 as u64),
                                            module.wrapping_add(692320 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709546592 as u64),
                                            module.wrapping_add(397408 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709547184 as u64),
                                            module.wrapping_add(686128 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709547672 as u64),
                                            module.wrapping_add(177920 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709547768 as u64),
                                            module.wrapping_add(615856 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709547776 as u64),
                                            module.wrapping_add(731488 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709551320 as u64),
                                            module.wrapping_add(6905264 as u64));
                                        prefix_write_sized::<8>(p,
                                            frame.wrapping_add(18446744073709551344 as u64),
                                            module.wrapping_add(6905232 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6880920 as u64),
                                            module.wrapping_add(18395994 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6882296 as u64),
                                            module.wrapping_add(677584470 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6882504 as u64),
                                            module.wrapping_add(1202238162 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6882776 as u64),
                                            module.wrapping_add(1557045106 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6883496 as u64),
                                            module.wrapping_add(728610974 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6883960 as u64),
                                            module.wrapping_add(575999606 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6886784 as u64),
                                            module.wrapping_add(1166937015 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6888064 as u64),
                                            module.wrapping_add(2079667175 as u64));
                                        prefix_write_sized::<8>(p,
                                            module.wrapping_add(6888424 as u64),
                                            module.wrapping_add(591874006 as u64));
                                        steps = 0 as u32;
                                        loop {
                                            if !(pc != 0x2c1c1b as u64 && (*p).error == 0
                                                && {
                                                    let fresh2 = steps;
                                                    steps = steps.wrapping_add(1);
                                                    fresh2 < 10000 as u32
                                                })
                                            {
                                                current_block = 5686670996243952276;
                                                break;
                                            }
                                            match pc {
                                                2864794 => {
                                                    pc = temari_spc_prefix_continuation_2bb69a(p, 
                                                        &raw mut regs as *mut u64,
                                                        module,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                    );
                                                }
                                                2865056 => {
                                                    pc = temari_spc_prefix_continuation_2bb7a0(p, 
                                                        &raw mut regs as *mut u64,
                                                        module,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                    );
                                                }
                                                2865296 => {
                                                    pc = temari_spc_prefix_continuation_2bb890(p, 
                                                        &raw mut regs as *mut u64,
                                                        module,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                    );
                                                }
                                                2874635 => {
                                                    pc = temari_spc_prefix_continuation_2bdd0b(p, 
                                                        &raw mut regs as *mut u64,
                                                        module,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                    );
                                                }
                                                2874736 => {
                                                    pc = temari_spc_prefix_continuation_2bdd70(p, 
                                                        &raw mut regs as *mut u64,
                                                        module,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                    );
                                                }
                                                2875178 => {
                                                    pc = temari_spc_prefix_continuation_2bdf2a(p, 
                                                        &raw mut regs as *mut u64,
                                                        module,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                        0 as u64,
                                                    );
                                                }
                                                _ => {
                                                    status = -(9 as i32);
                                                    current_block = 3567786063977906875;
                                                    break;
                                                }
                                            }
                                        }
                                        match current_block {
                                            3567786063977906875 => {}
                                            _ => {
                                                if (*p).error != 0 || pc != 0x2c1c1b as u64 {
                                                    status = -(10 as i32);
                                                } else {
                                                    if produce_prefix == 4 as u32 {
                                                        steps = 0 as u32;
                                                        loop {
                                                            if !(pc != 0x30cff0 as u64 && (*p).error == 0
                                                                && {
                                                                    let fresh3 = steps;
                                                                    steps = steps.wrapping_add(1);
                                                                    fresh3
                                                                        < 1000000 as i32 as u32
                                                                })
                                                            {
                                                                current_block = 15346263935044404569;
                                                                break;
                                                            }
                                                            match pc {
                                                                2890779 => {
                                                                    pc = temari_spc_key_setup_2c1c1b(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2890848 => {
                                                                    pc = temari_spc_key_setup_2c1c60(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2890987 => {
                                                                    pc = temari_spc_key_setup_2c1ceb(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2891104 => {
                                                                    pc = temari_spc_key_setup_2c1d60(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2891415 => {
                                                                    pc = temari_spc_key_setup_2c1e97(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2891472 => {
                                                                    pc = temari_spc_key_setup_2c1ed0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2891907 => {
                                                                    pc = temari_spc_key_setup_2c2083(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2891968 => {
                                                                    pc = temari_spc_key_setup_2c20c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2892191 => {
                                                                    pc = temari_spc_key_setup_2c219f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2895984 => {
                                                                    pc = temari_spc_key_setup_2c3070(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2896181 => {
                                                                    pc = temari_spc_key_setup_2c3135(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2896240 => {
                                                                    pc = temari_spc_key_setup_2c3170(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2896372 => {
                                                                    pc = temari_spc_key_setup_2c31f4(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2898928 => {
                                                                    pc = temari_spc_key_setup_2c3bf0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2899124 => {
                                                                    pc = temari_spc_key_setup_2c3cb4(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2899424 => {
                                                                    pc = temari_spc_key_setup_2c3de0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2899543 => {
                                                                    pc = temari_spc_key_setup_2c3e57(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2901968 => {
                                                                    pc = temari_spc_key_setup_2c47d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2902172 => {
                                                                    pc = temari_spc_key_setup_2c489c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2903041 => {
                                                                    pc = temari_spc_key_setup_2c4c01(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2903296 => {
                                                                    pc = temari_spc_key_setup_2c4d00(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2903427 => {
                                                                    pc = temari_spc_key_setup_2c4d83(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2905216 => {
                                                                    pc = temari_spc_key_setup_2c5480(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2905439 => {
                                                                    pc = temari_spc_key_setup_2c555f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2905721 => {
                                                                    pc = temari_spc_key_setup_2c5679(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2905920 => {
                                                                    pc = temari_spc_key_setup_2c5740(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2906050 => {
                                                                    pc = temari_spc_key_setup_2c57c2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2906192 => {
                                                                    pc = temari_spc_key_setup_2c5850(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2906967 => {
                                                                    pc = temari_spc_key_setup_2c5b57(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2908224 => {
                                                                    pc = temari_spc_key_setup_2c6040(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2908366 => {
                                                                    pc = temari_spc_key_setup_2c60ce(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2908512 => {
                                                                    pc = temari_spc_key_setup_2c6160(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2908528 => {
                                                                    pc = temari_spc_key_setup_2c6170(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2908609 => {
                                                                    pc = temari_spc_key_setup_2c61c1(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2908985 => {
                                                                    pc = temari_spc_key_setup_2c6339(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909008 => {
                                                                    pc = temari_spc_key_setup_2c6350(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909011 => {
                                                                    pc = temari_spc_key_setup_2c6353(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909058 => {
                                                                    pc = temari_spc_key_setup_2c6382(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909088 => {
                                                                    pc = temari_spc_key_setup_2c63a0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909091 => {
                                                                    pc = temari_spc_key_setup_2c63a3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909139 => {
                                                                    pc = temari_spc_key_setup_2c63d3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909168 => {
                                                                    pc = temari_spc_key_setup_2c63f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909171 => {
                                                                    pc = temari_spc_key_setup_2c63f3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909225 => {
                                                                    pc = temari_spc_key_setup_2c6429(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909248 => {
                                                                    pc = temari_spc_key_setup_2c6440(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909251 => {
                                                                    pc = temari_spc_key_setup_2c6443(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909304 => {
                                                                    pc = temari_spc_key_setup_2c6478(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909328 => {
                                                                    pc = temari_spc_key_setup_2c6490(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909331 => {
                                                                    pc = temari_spc_key_setup_2c6493(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909378 => {
                                                                    pc = temari_spc_key_setup_2c64c2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909408 => {
                                                                    pc = temari_spc_key_setup_2c64e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909411 => {
                                                                    pc = temari_spc_key_setup_2c64e3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909465 => {
                                                                    pc = temari_spc_key_setup_2c6519(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909488 => {
                                                                    pc = temari_spc_key_setup_2c6530(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909491 => {
                                                                    pc = temari_spc_key_setup_2c6533(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909538 => {
                                                                    pc = temari_spc_key_setup_2c6562(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2909549 => {
                                                                    pc = temari_spc_key_setup_2c656d(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2910784 => {
                                                                    pc = temari_spc_key_setup_2c6a40(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2910907 => {
                                                                    pc = temari_spc_key_setup_2c6abb(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911040 => {
                                                                    pc = temari_spc_key_setup_2c6b40(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911055 => {
                                                                    pc = temari_spc_key_setup_2c6b4f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911169 => {
                                                                    pc = temari_spc_key_setup_2c6bc1(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911778 => {
                                                                    pc = temari_spc_key_setup_2c6e22(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911792 => {
                                                                    pc = temari_spc_key_setup_2c6e30(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911795 => {
                                                                    pc = temari_spc_key_setup_2c6e33(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911848 => {
                                                                    pc = temari_spc_key_setup_2c6e68(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911872 => {
                                                                    pc = temari_spc_key_setup_2c6e80(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911875 => {
                                                                    pc = temari_spc_key_setup_2c6e83(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911928 => {
                                                                    pc = temari_spc_key_setup_2c6eb8(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911952 => {
                                                                    pc = temari_spc_key_setup_2c6ed0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2911955 => {
                                                                    pc = temari_spc_key_setup_2c6ed3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912005 => {
                                                                    pc = temari_spc_key_setup_2c6f05(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912032 => {
                                                                    pc = temari_spc_key_setup_2c6f20(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912035 => {
                                                                    pc = temari_spc_key_setup_2c6f23(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912088 => {
                                                                    pc = temari_spc_key_setup_2c6f58(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912112 => {
                                                                    pc = temari_spc_key_setup_2c6f70(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912115 => {
                                                                    pc = temari_spc_key_setup_2c6f73(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912168 => {
                                                                    pc = temari_spc_key_setup_2c6fa8(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912192 => {
                                                                    pc = temari_spc_key_setup_2c6fc0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912195 => {
                                                                    pc = temari_spc_key_setup_2c6fc3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912245 => {
                                                                    pc = temari_spc_key_setup_2c6ff5(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912272 => {
                                                                    pc = temari_spc_key_setup_2c7010(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912275 => {
                                                                    pc = temari_spc_key_setup_2c7013(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912324 => {
                                                                    pc = temari_spc_key_setup_2c7044(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2912334 => {
                                                                    pc = temari_spc_key_setup_2c704e(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2915584 => {
                                                                    pc = temari_spc_key_setup_2c7d00(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2915709 => {
                                                                    pc = temari_spc_key_setup_2c7d7d(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2915733 => {
                                                                    pc = temari_spc_key_setup_2c7d95(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916080 => {
                                                                    pc = temari_spc_key_setup_2c7ef0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916091 => {
                                                                    pc = temari_spc_key_setup_2c7efb(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916168 => {
                                                                    pc = temari_spc_key_setup_2c7f48(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916343 => {
                                                                    pc = temari_spc_key_setup_2c7ff7(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916368 => {
                                                                    pc = temari_spc_key_setup_2c8010(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916371 => {
                                                                    pc = temari_spc_key_setup_2c8013(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916425 => {
                                                                    pc = temari_spc_key_setup_2c8049(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916448 => {
                                                                    pc = temari_spc_key_setup_2c8060(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916451 => {
                                                                    pc = temari_spc_key_setup_2c8063(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916505 => {
                                                                    pc = temari_spc_key_setup_2c8099(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916528 => {
                                                                    pc = temari_spc_key_setup_2c80b0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916531 => {
                                                                    pc = temari_spc_key_setup_2c80b3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916580 => {
                                                                    pc = temari_spc_key_setup_2c80e4(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916608 => {
                                                                    pc = temari_spc_key_setup_2c8100(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916611 => {
                                                                    pc = temari_spc_key_setup_2c8103(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916665 => {
                                                                    pc = temari_spc_key_setup_2c8139(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916688 => {
                                                                    pc = temari_spc_key_setup_2c8150(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916691 => {
                                                                    pc = temari_spc_key_setup_2c8153(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916740 => {
                                                                    pc = temari_spc_key_setup_2c8184(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916768 => {
                                                                    pc = temari_spc_key_setup_2c81a0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916771 => {
                                                                    pc = temari_spc_key_setup_2c81a3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916820 => {
                                                                    pc = temari_spc_key_setup_2c81d4(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916848 => {
                                                                    pc = temari_spc_key_setup_2c81f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916851 => {
                                                                    pc = temari_spc_key_setup_2c81f3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916952 => {
                                                                    pc = temari_spc_key_setup_2c8258(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2916962 => {
                                                                    pc = temari_spc_key_setup_2c8262(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2917456 => {
                                                                    pc = temari_spc_key_setup_2c8450(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2917577 => {
                                                                    pc = temari_spc_key_setup_2c84c9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2921680 => {
                                                                    pc = temari_spc_key_setup_2c94d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2921689 => {
                                                                    pc = temari_spc_key_setup_2c94d9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2921902 => {
                                                                    pc = temari_spc_key_setup_2c95ae(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922082 => {
                                                                    pc = temari_spc_key_setup_2c9662(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922112 => {
                                                                    pc = temari_spc_key_setup_2c9680(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922114 => {
                                                                    pc = temari_spc_key_setup_2c9682(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922168 => {
                                                                    pc = temari_spc_key_setup_2c96b8(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922192 => {
                                                                    pc = temari_spc_key_setup_2c96d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922194 => {
                                                                    pc = temari_spc_key_setup_2c96d2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922237 => {
                                                                    pc = temari_spc_key_setup_2c96fd(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922256 => {
                                                                    pc = temari_spc_key_setup_2c9710(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922258 => {
                                                                    pc = temari_spc_key_setup_2c9712(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922301 => {
                                                                    pc = temari_spc_key_setup_2c973d(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922320 => {
                                                                    pc = temari_spc_key_setup_2c9750(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922322 => {
                                                                    pc = temari_spc_key_setup_2c9752(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922364 => {
                                                                    pc = temari_spc_key_setup_2c977c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922384 => {
                                                                    pc = temari_spc_key_setup_2c9790(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922386 => {
                                                                    pc = temari_spc_key_setup_2c9792(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922437 => {
                                                                    pc = temari_spc_key_setup_2c97c5(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922464 => {
                                                                    pc = temari_spc_key_setup_2c97e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922466 => {
                                                                    pc = temari_spc_key_setup_2c97e2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922530 => {
                                                                    pc = temari_spc_key_setup_2c9822(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922560 => {
                                                                    pc = temari_spc_key_setup_2c9840(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922562 => {
                                                                    pc = temari_spc_key_setup_2c9842(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922728 => {
                                                                    pc = temari_spc_key_setup_2c98e8(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2922737 => {
                                                                    pc = temari_spc_key_setup_2c98f1(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2924608 => {
                                                                    pc = temari_spc_key_setup_2ca040(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2924731 => {
                                                                    pc = temari_spc_key_setup_2ca0bb(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928128 => {
                                                                    pc = temari_spc_key_setup_2cae00(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928143 => {
                                                                    pc = temari_spc_key_setup_2cae0f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928209 => {
                                                                    pc = temari_spc_key_setup_2cae51(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928374 => {
                                                                    pc = temari_spc_key_setup_2caef6(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928400 => {
                                                                    pc = temari_spc_key_setup_2caf10(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928402 => {
                                                                    pc = temari_spc_key_setup_2caf12(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928457 => {
                                                                    pc = temari_spc_key_setup_2caf49(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928480 => {
                                                                    pc = temari_spc_key_setup_2caf60(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928482 => {
                                                                    pc = temari_spc_key_setup_2caf62(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928541 => {
                                                                    pc = temari_spc_key_setup_2caf9d(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928560 => {
                                                                    pc = temari_spc_key_setup_2cafb0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928562 => {
                                                                    pc = temari_spc_key_setup_2cafb2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928609 => {
                                                                    pc = temari_spc_key_setup_2cafe1(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928640 => {
                                                                    pc = temari_spc_key_setup_2cb000(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928642 => {
                                                                    pc = temari_spc_key_setup_2cb002(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928684 => {
                                                                    pc = temari_spc_key_setup_2cb02c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928704 => {
                                                                    pc = temari_spc_key_setup_2cb040(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928706 => {
                                                                    pc = temari_spc_key_setup_2cb042(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928748 => {
                                                                    pc = temari_spc_key_setup_2cb06c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928768 => {
                                                                    pc = temari_spc_key_setup_2cb080(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928770 => {
                                                                    pc = temari_spc_key_setup_2cb082(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928813 => {
                                                                    pc = temari_spc_key_setup_2cb0ad(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928832 => {
                                                                    pc = temari_spc_key_setup_2cb0c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928834 => {
                                                                    pc = temari_spc_key_setup_2cb0c2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928880 => {
                                                                    pc = temari_spc_key_setup_2cb0f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2928889 => {
                                                                    pc = temari_spc_key_setup_2cb0f9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2929568 => {
                                                                    pc = temari_spc_key_setup_2cb3a0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2929688 => {
                                                                    pc = temari_spc_key_setup_2cb418(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2929920 => {
                                                                    pc = temari_spc_key_setup_2cb500(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2929936 => {
                                                                    pc = temari_spc_key_setup_2cb510(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930014 => {
                                                                    pc = temari_spc_key_setup_2cb55e(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930327 => {
                                                                    pc = temari_spc_key_setup_2cb697(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930352 => {
                                                                    pc = temari_spc_key_setup_2cb6b0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930355 => {
                                                                    pc = temari_spc_key_setup_2cb6b3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930408 => {
                                                                    pc = temari_spc_key_setup_2cb6e8(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930432 => {
                                                                    pc = temari_spc_key_setup_2cb700(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930435 => {
                                                                    pc = temari_spc_key_setup_2cb703(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930484 => {
                                                                    pc = temari_spc_key_setup_2cb734(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930512 => {
                                                                    pc = temari_spc_key_setup_2cb750(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930515 => {
                                                                    pc = temari_spc_key_setup_2cb753(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930567 => {
                                                                    pc = temari_spc_key_setup_2cb787(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930592 => {
                                                                    pc = temari_spc_key_setup_2cb7a0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930595 => {
                                                                    pc = temari_spc_key_setup_2cb7a3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930649 => {
                                                                    pc = temari_spc_key_setup_2cb7d9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930672 => {
                                                                    pc = temari_spc_key_setup_2cb7f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930675 => {
                                                                    pc = temari_spc_key_setup_2cb7f3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930723 => {
                                                                    pc = temari_spc_key_setup_2cb823(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930752 => {
                                                                    pc = temari_spc_key_setup_2cb840(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930755 => {
                                                                    pc = temari_spc_key_setup_2cb843(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930803 => {
                                                                    pc = temari_spc_key_setup_2cb873(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930832 => {
                                                                    pc = temari_spc_key_setup_2cb890(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930835 => {
                                                                    pc = temari_spc_key_setup_2cb893(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930882 => {
                                                                    pc = temari_spc_key_setup_2cb8c2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2930893 => {
                                                                    pc = temari_spc_key_setup_2cb8cd(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2931488 => {
                                                                    pc = temari_spc_key_setup_2cbb20(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2931625 => {
                                                                    pc = temari_spc_key_setup_2cbba9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2931728 => {
                                                                    pc = temari_spc_key_setup_2cbc10(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2931744 => {
                                                                    pc = temari_spc_key_setup_2cbc20(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2931832 => {
                                                                    pc = temari_spc_key_setup_2cbc78(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2932863 => {
                                                                    pc = temari_spc_key_setup_2cc07f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2932880 => {
                                                                    pc = temari_spc_key_setup_2cc090(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2932884 => {
                                                                    pc = temari_spc_key_setup_2cc094(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2932939 => {
                                                                    pc = temari_spc_key_setup_2cc0cb(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2932960 => {
                                                                    pc = temari_spc_key_setup_2cc0e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2932963 => {
                                                                    pc = temari_spc_key_setup_2cc0e3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933025 => {
                                                                    pc = temari_spc_key_setup_2cc121(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933056 => {
                                                                    pc = temari_spc_key_setup_2cc140(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933059 => {
                                                                    pc = temari_spc_key_setup_2cc143(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933116 => {
                                                                    pc = temari_spc_key_setup_2cc17c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933136 => {
                                                                    pc = temari_spc_key_setup_2cc190(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933139 => {
                                                                    pc = temari_spc_key_setup_2cc193(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933195 => {
                                                                    pc = temari_spc_key_setup_2cc1cb(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933216 => {
                                                                    pc = temari_spc_key_setup_2cc1e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933219 => {
                                                                    pc = temari_spc_key_setup_2cc1e3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933272 => {
                                                                    pc = temari_spc_key_setup_2cc218(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933296 => {
                                                                    pc = temari_spc_key_setup_2cc230(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933299 => {
                                                                    pc = temari_spc_key_setup_2cc233(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933351 => {
                                                                    pc = temari_spc_key_setup_2cc267(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933376 => {
                                                                    pc = temari_spc_key_setup_2cc280(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933379 => {
                                                                    pc = temari_spc_key_setup_2cc283(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933430 => {
                                                                    pc = temari_spc_key_setup_2cc2b6(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2933438 => {
                                                                    pc = temari_spc_key_setup_2cc2be(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2938192 => {
                                                                    pc = temari_spc_key_setup_2cd550(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2938319 => {
                                                                    pc = temari_spc_key_setup_2cd5cf(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2938848 => {
                                                                    pc = temari_spc_key_setup_2cd7e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2939723 => {
                                                                    pc = temari_spc_key_setup_2cdb4b(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2942032 => {
                                                                    pc = temari_spc_key_setup_2ce450(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2942152 => {
                                                                    pc = temari_spc_key_setup_2ce4c8(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2942368 => {
                                                                    pc = temari_spc_key_setup_2ce5a0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2943523 => {
                                                                    pc = temari_spc_key_setup_2cea23(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2946016 => {
                                                                    pc = temari_spc_key_setup_2cf3e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2946188 => {
                                                                    pc = temari_spc_key_setup_2cf48c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2946448 => {
                                                                    pc = temari_spc_key_setup_2cf590(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2947671 => {
                                                                    pc = temari_spc_key_setup_2cfa57(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2953920 => {
                                                                    pc = temari_spc_key_setup_2d12c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2954043 => {
                                                                    pc = temari_spc_key_setup_2d133b(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2954672 => {
                                                                    pc = temari_spc_key_setup_2d15b0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2955637 => {
                                                                    pc = temari_spc_key_setup_2d1975(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2957552 => {
                                                                    pc = temari_spc_key_setup_2d20f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2957681 => {
                                                                    pc = temari_spc_key_setup_2d2171(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2957856 => {
                                                                    pc = temari_spc_key_setup_2d2220(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2957872 => {
                                                                    pc = temari_spc_key_setup_2d2230(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2957944 => {
                                                                    pc = temari_spc_key_setup_2d2278(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958118 => {
                                                                    pc = temari_spc_key_setup_2d2326(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958144 => {
                                                                    pc = temari_spc_key_setup_2d2340(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958147 => {
                                                                    pc = temari_spc_key_setup_2d2343(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958195 => {
                                                                    pc = temari_spc_key_setup_2d2373(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958224 => {
                                                                    pc = temari_spc_key_setup_2d2390(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958227 => {
                                                                    pc = temari_spc_key_setup_2d2393(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958276 => {
                                                                    pc = temari_spc_key_setup_2d23c4(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958304 => {
                                                                    pc = temari_spc_key_setup_2d23e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958307 => {
                                                                    pc = temari_spc_key_setup_2d23e3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958356 => {
                                                                    pc = temari_spc_key_setup_2d2414(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958384 => {
                                                                    pc = temari_spc_key_setup_2d2430(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958387 => {
                                                                    pc = temari_spc_key_setup_2d2433(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958435 => {
                                                                    pc = temari_spc_key_setup_2d2463(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958464 => {
                                                                    pc = temari_spc_key_setup_2d2480(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958467 => {
                                                                    pc = temari_spc_key_setup_2d2483(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958515 => {
                                                                    pc = temari_spc_key_setup_2d24b3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958544 => {
                                                                    pc = temari_spc_key_setup_2d24d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958547 => {
                                                                    pc = temari_spc_key_setup_2d24d3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958596 => {
                                                                    pc = temari_spc_key_setup_2d2504(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958624 => {
                                                                    pc = temari_spc_key_setup_2d2520(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958627 => {
                                                                    pc = temari_spc_key_setup_2d2523(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958675 => {
                                                                    pc = temari_spc_key_setup_2d2553(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958684 => {
                                                                    pc = temari_spc_key_setup_2d255c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958832 => {
                                                                    pc = temari_spc_key_setup_2d25f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2958977 => {
                                                                    pc = temari_spc_key_setup_2d2681(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2960256 => {
                                                                    pc = temari_spc_key_setup_2d2b80(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2962292 => {
                                                                    pc = temari_spc_key_setup_2d3374(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2967792 => {
                                                                    pc = temari_spc_key_setup_2d48f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2967928 => {
                                                                    pc = temari_spc_key_setup_2d4978(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2969520 => {
                                                                    pc = temari_spc_key_setup_2d4fb0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2970196 => {
                                                                    pc = temari_spc_key_setup_2d5254(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2972608 => {
                                                                    pc = temari_spc_key_setup_2d5bc0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2972725 => {
                                                                    pc = temari_spc_key_setup_2d5c35(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973008 => {
                                                                    pc = temari_spc_key_setup_2d5d50(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973024 => {
                                                                    pc = temari_spc_key_setup_2d5d60(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973142 => {
                                                                    pc = temari_spc_key_setup_2d5dd6(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973813 => {
                                                                    pc = temari_spc_key_setup_2d6075(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973840 => {
                                                                    pc = temari_spc_key_setup_2d6090(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973843 => {
                                                                    pc = temari_spc_key_setup_2d6093(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973909 => {
                                                                    pc = temari_spc_key_setup_2d60d5(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973936 => {
                                                                    pc = temari_spc_key_setup_2d60f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973939 => {
                                                                    pc = temari_spc_key_setup_2d60f3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2973989 => {
                                                                    pc = temari_spc_key_setup_2d6125(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974016 => {
                                                                    pc = temari_spc_key_setup_2d6140(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974019 => {
                                                                    pc = temari_spc_key_setup_2d6143(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974084 => {
                                                                    pc = temari_spc_key_setup_2d6184(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974112 => {
                                                                    pc = temari_spc_key_setup_2d61a0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974115 => {
                                                                    pc = temari_spc_key_setup_2d61a3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974164 => {
                                                                    pc = temari_spc_key_setup_2d61d4(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974192 => {
                                                                    pc = temari_spc_key_setup_2d61f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974195 => {
                                                                    pc = temari_spc_key_setup_2d61f3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974247 => {
                                                                    pc = temari_spc_key_setup_2d6227(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974272 => {
                                                                    pc = temari_spc_key_setup_2d6240(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974275 => {
                                                                    pc = temari_spc_key_setup_2d6243(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974328 => {
                                                                    pc = temari_spc_key_setup_2d6278(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974352 => {
                                                                    pc = temari_spc_key_setup_2d6290(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974355 => {
                                                                    pc = temari_spc_key_setup_2d6293(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974403 => {
                                                                    pc = temari_spc_key_setup_2d62c3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2974412 => {
                                                                    pc = temari_spc_key_setup_2d62cc(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2977568 => {
                                                                    pc = temari_spc_key_setup_2d6f20(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2977686 => {
                                                                    pc = temari_spc_key_setup_2d6f96(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2978000 => {
                                                                    pc = temari_spc_key_setup_2d70d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2978817 => {
                                                                    pc = temari_spc_key_setup_2d7401(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2980288 => {
                                                                    pc = temari_spc_key_setup_2d79c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2980631 => {
                                                                    pc = temari_spc_key_setup_2d7b17(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2980768 => {
                                                                    pc = temari_spc_key_setup_2d7ba0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2980895 => {
                                                                    pc = temari_spc_key_setup_2d7c1f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2980992 => {
                                                                    pc = temari_spc_key_setup_2d7c80(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2981938 => {
                                                                    pc = temari_spc_key_setup_2d8032(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2982496 => {
                                                                    pc = temari_spc_key_setup_2d8260(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2982624 => {
                                                                    pc = temari_spc_key_setup_2d82e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2982720 => {
                                                                    pc = temari_spc_key_setup_2d8340(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2983726 => {
                                                                    pc = temari_spc_key_setup_2d872e(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2985904 => {
                                                                    pc = temari_spc_key_setup_2d8fb0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2986024 => {
                                                                    pc = temari_spc_key_setup_2d9028(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2986256 => {
                                                                    pc = temari_spc_key_setup_2d9110(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2987558 => {
                                                                    pc = temari_spc_key_setup_2d9626(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2989344 => {
                                                                    pc = temari_spc_key_setup_2d9d20(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2989465 => {
                                                                    pc = temari_spc_key_setup_2d9d99(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2989664 => {
                                                                    pc = temari_spc_key_setup_2d9e60(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2991087 => {
                                                                    pc = temari_spc_key_setup_2da3ef(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2994432 => {
                                                                    pc = temari_spc_key_setup_2db100(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2994559 => {
                                                                    pc = temari_spc_key_setup_2db17f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2994896 => {
                                                                    pc = temari_spc_key_setup_2db2d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2995845 => {
                                                                    pc = temari_spc_key_setup_2db685(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2998800 => {
                                                                    pc = temari_spc_key_setup_2dc210(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2998926 => {
                                                                    pc = temari_spc_key_setup_2dc28e(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                2999200 => {
                                                                    pc = temari_spc_key_setup_2dc3a0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3000367 => {
                                                                    pc = temari_spc_key_setup_2dc82f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3003168 => {
                                                                    pc = temari_spc_key_setup_2dd320(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3003286 => {
                                                                    pc = temari_spc_key_setup_2dd396(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3003584 => {
                                                                    pc = temari_spc_key_setup_2dd4c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3004543 => {
                                                                    pc = temari_spc_key_setup_2dd87f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3005632 => {
                                                                    pc = temari_spc_key_setup_2ddcc0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3005773 => {
                                                                    pc = temari_spc_key_setup_2ddd4d(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3005904 => {
                                                                    pc = temari_spc_key_setup_2dddd0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3007016 => {
                                                                    pc = temari_spc_key_setup_2de228(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3008256 => {
                                                                    pc = temari_spc_key_setup_2de700(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3008383 => {
                                                                    pc = temari_spc_key_setup_2de77f(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3008544 => {
                                                                    pc = temari_spc_key_setup_2de820(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3009649 => {
                                                                    pc = temari_spc_key_setup_2dec71(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3011712 => {
                                                                    pc = temari_spc_key_setup_2df480(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3011834 => {
                                                                    pc = temari_spc_key_setup_2df4fa(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3012048 => {
                                                                    pc = temari_spc_key_setup_2df5d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3013102 => {
                                                                    pc = temari_spc_key_setup_2df9ee(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3015760 => {
                                                                    pc = temari_spc_key_setup_2e0450(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3015883 => {
                                                                    pc = temari_spc_key_setup_2e04cb(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3016128 => {
                                                                    pc = temari_spc_key_setup_2e05c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3017415 => {
                                                                    pc = temari_spc_key_setup_2e0ac7(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3023424 => {
                                                                    pc = temari_spc_key_setup_2e2240(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3023543 => {
                                                                    pc = temari_spc_key_setup_2e22b7(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3024176 => {
                                                                    pc = temari_spc_key_setup_2e2530(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3025028 => {
                                                                    pc = temari_spc_key_setup_2e2884(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3026896 => {
                                                                    pc = temari_spc_key_setup_2e2fd0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3027032 => {
                                                                    pc = temari_spc_key_setup_2e3058(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3027200 => {
                                                                    pc = temari_spc_key_setup_2e3100(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3028051 => {
                                                                    pc = temari_spc_key_setup_2e3453(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3028448 => {
                                                                    pc = temari_spc_key_setup_2e35e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3028584 => {
                                                                    pc = temari_spc_key_setup_2e3668(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3028656 => {
                                                                    pc = temari_spc_key_setup_2e36b0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3029914 => {
                                                                    pc = temari_spc_key_setup_2e3b9a(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3035616 => {
                                                                    pc = temari_spc_key_setup_2e51e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3035739 => {
                                                                    pc = temari_spc_key_setup_2e525b(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3036384 => {
                                                                    pc = temari_spc_key_setup_2e54e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3037345 => {
                                                                    pc = temari_spc_key_setup_2e58a1(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3040368 => {
                                                                    pc = temari_spc_key_setup_2e6470(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3040488 => {
                                                                    pc = temari_spc_key_setup_2e64e8(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3040784 => {
                                                                    pc = temari_spc_key_setup_2e6610(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3041757 => {
                                                                    pc = temari_spc_key_setup_2e69dd(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3044784 => {
                                                                    pc = temari_spc_key_setup_2e75b0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3044907 => {
                                                                    pc = temari_spc_key_setup_2e762b(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3045232 => {
                                                                    pc = temari_spc_key_setup_2e7770(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3046115 => {
                                                                    pc = temari_spc_key_setup_2e7ae3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3046912 => {
                                                                    pc = temari_spc_key_setup_2e7e00(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3047034 => {
                                                                    pc = temari_spc_key_setup_2e7e7a(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3047136 => {
                                                                    pc = temari_spc_key_setup_2e7ee0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3048343 => {
                                                                    pc = temari_spc_key_setup_2e8397(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3050912 => {
                                                                    pc = temari_spc_key_setup_2e8da0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3051037 => {
                                                                    pc = temari_spc_key_setup_2e8e1d(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3051328 => {
                                                                    pc = temari_spc_key_setup_2e8f40(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3053077 => {
                                                                    pc = temari_spc_key_setup_2e9615(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3057392 => {
                                                                    pc = temari_spc_key_setup_2ea6f0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3057520 => {
                                                                    pc = temari_spc_key_setup_2ea770(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3057984 => {
                                                                    pc = temari_spc_key_setup_2ea940(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3058860 => {
                                                                    pc = temari_spc_key_setup_2eacac(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3062592 => {
                                                                    pc = temari_spc_key_setup_2ebb40(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3062713 => {
                                                                    pc = temari_spc_key_setup_2ebbb9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3063072 => {
                                                                    pc = temari_spc_key_setup_2ebd20(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3064200 => {
                                                                    pc = temari_spc_key_setup_2ec188(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3065616 => {
                                                                    pc = temari_spc_key_setup_2ec710(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3065740 => {
                                                                    pc = temari_spc_key_setup_2ec78c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3065888 => {
                                                                    pc = temari_spc_key_setup_2ec820(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3067141 => {
                                                                    pc = temari_spc_key_setup_2ecd05(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3074352 => {
                                                                    pc = temari_spc_key_setup_2ee930(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3074477 => {
                                                                    pc = temari_spc_key_setup_2ee9ad(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3075248 => {
                                                                    pc = temari_spc_key_setup_2eecb0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3076312 => {
                                                                    pc = temari_spc_key_setup_2ef0d8(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3085152 => {
                                                                    pc = temari_spc_key_setup_2f1360(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3085279 => {
                                                                    pc = temari_spc_key_setup_2f13df(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3086176 => {
                                                                    pc = temari_spc_key_setup_2f1760(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3087142 => {
                                                                    pc = temari_spc_key_setup_2f1b26(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3088560 => {
                                                                    pc = temari_spc_key_setup_2f20b0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3088684 => {
                                                                    pc = temari_spc_key_setup_2f212c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3088816 => {
                                                                    pc = temari_spc_key_setup_2f21b0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3089654 => {
                                                                    pc = temari_spc_key_setup_2f24f6(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3090064 => {
                                                                    pc = temari_spc_key_setup_2f2690(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3090220 => {
                                                                    pc = temari_spc_key_setup_2f272c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3090288 => {
                                                                    pc = temari_spc_key_setup_2f2770(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3090406 => {
                                                                    pc = temari_spc_key_setup_2f27e6(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3090464 => {
                                                                    pc = temari_spc_key_setup_2f2820(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3092151 => {
                                                                    pc = temari_spc_key_setup_2f2eb7(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3097696 => {
                                                                    pc = temari_spc_key_setup_2f4460(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3097822 => {
                                                                    pc = temari_spc_key_setup_2f44de(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3098400 => {
                                                                    pc = temari_spc_key_setup_2f4720(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3099419 => {
                                                                    pc = temari_spc_key_setup_2f4b1b(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3102432 => {
                                                                    pc = temari_spc_key_setup_2f56e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3102554 => {
                                                                    pc = temari_spc_key_setup_2f575a(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3102864 => {
                                                                    pc = temari_spc_key_setup_2f5890(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3103868 => {
                                                                    pc = temari_spc_key_setup_2f5c7c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3106944 => {
                                                                    pc = temari_spc_key_setup_2f6880(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3107066 => {
                                                                    pc = temari_spc_key_setup_2f68fa(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3107408 => {
                                                                    pc = temari_spc_key_setup_2f6a50(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3108596 => {
                                                                    pc = temari_spc_key_setup_2f6ef4(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3111008 => {
                                                                    pc = temari_spc_key_setup_2f7860(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3111129 => {
                                                                    pc = temari_spc_key_setup_2f78d9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3112560 => {
                                                                    pc = temari_spc_key_setup_2f7e70(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3113370 => {
                                                                    pc = temari_spc_key_setup_2f819a(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3113920 => {
                                                                    pc = temari_spc_key_setup_2f83c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3114039 => {
                                                                    pc = temari_spc_key_setup_2f8437(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3115936 => {
                                                                    pc = temari_spc_key_setup_2f8ba0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3115952 => {
                                                                    pc = temari_spc_key_setup_2f8bb0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116023 => {
                                                                    pc = temari_spc_key_setup_2f8bf7(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116201 => {
                                                                    pc = temari_spc_key_setup_2f8ca9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116224 => {
                                                                    pc = temari_spc_key_setup_2f8cc0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116227 => {
                                                                    pc = temari_spc_key_setup_2f8cc3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116291 => {
                                                                    pc = temari_spc_key_setup_2f8d03(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116320 => {
                                                                    pc = temari_spc_key_setup_2f8d20(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116323 => {
                                                                    pc = temari_spc_key_setup_2f8d23(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116377 => {
                                                                    pc = temari_spc_key_setup_2f8d59(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116400 => {
                                                                    pc = temari_spc_key_setup_2f8d70(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116403 => {
                                                                    pc = temari_spc_key_setup_2f8d73(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116450 => {
                                                                    pc = temari_spc_key_setup_2f8da2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116480 => {
                                                                    pc = temari_spc_key_setup_2f8dc0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116483 => {
                                                                    pc = temari_spc_key_setup_2f8dc3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116531 => {
                                                                    pc = temari_spc_key_setup_2f8df3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116560 => {
                                                                    pc = temari_spc_key_setup_2f8e10(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116563 => {
                                                                    pc = temari_spc_key_setup_2f8e13(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116614 => {
                                                                    pc = temari_spc_key_setup_2f8e46(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116640 => {
                                                                    pc = temari_spc_key_setup_2f8e60(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116643 => {
                                                                    pc = temari_spc_key_setup_2f8e63(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116694 => {
                                                                    pc = temari_spc_key_setup_2f8e96(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116720 => {
                                                                    pc = temari_spc_key_setup_2f8eb0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116723 => {
                                                                    pc = temari_spc_key_setup_2f8eb3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116770 => {
                                                                    pc = temari_spc_key_setup_2f8ee2(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116781 => {
                                                                    pc = temari_spc_key_setup_2f8eed(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3116992 => {
                                                                    pc = temari_spc_key_setup_2f8fc0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117116 => {
                                                                    pc = temari_spc_key_setup_2f903c(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117248 => {
                                                                    pc = temari_spc_key_setup_2f90c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117264 => {
                                                                    pc = temari_spc_key_setup_2f90d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117355 => {
                                                                    pc = temari_spc_key_setup_2f912b(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117767 => {
                                                                    pc = temari_spc_key_setup_2f92c7(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117792 => {
                                                                    pc = temari_spc_key_setup_2f92e0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117795 => {
                                                                    pc = temari_spc_key_setup_2f92e3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117846 => {
                                                                    pc = temari_spc_key_setup_2f9316(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117872 => {
                                                                    pc = temari_spc_key_setup_2f9330(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117875 => {
                                                                    pc = temari_spc_key_setup_2f9333(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117929 => {
                                                                    pc = temari_spc_key_setup_2f9369(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117952 => {
                                                                    pc = temari_spc_key_setup_2f9380(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3117955 => {
                                                                    pc = temari_spc_key_setup_2f9383(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118009 => {
                                                                    pc = temari_spc_key_setup_2f93b9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118032 => {
                                                                    pc = temari_spc_key_setup_2f93d0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118035 => {
                                                                    pc = temari_spc_key_setup_2f93d3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118089 => {
                                                                    pc = temari_spc_key_setup_2f9409(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118112 => {
                                                                    pc = temari_spc_key_setup_2f9420(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118115 => {
                                                                    pc = temari_spc_key_setup_2f9423(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118167 => {
                                                                    pc = temari_spc_key_setup_2f9457(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118192 => {
                                                                    pc = temari_spc_key_setup_2f9470(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118195 => {
                                                                    pc = temari_spc_key_setup_2f9473(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118249 => {
                                                                    pc = temari_spc_key_setup_2f94a9(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118272 => {
                                                                    pc = temari_spc_key_setup_2f94c0(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118275 => {
                                                                    pc = temari_spc_key_setup_2f94c3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118323 => {
                                                                    pc = temari_spc_key_setup_2f94f3(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3118334 => {
                                                                    pc = temari_spc_key_setup_2f94fe(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3120752 => {
                                                                    pc = temari_spc_key_setup_2f9e70(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3120925 => {
                                                                    pc = temari_spc_key_setup_2f9f1d(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3137840 => {
                                                                    pc = temari_spc_key_setup_2fe130(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                3139109 => {
                                                                    pc = temari_spc_key_setup_2fe625(p, 
                                                                        &raw mut regs as *mut u64,
                                                                        module,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                        0 as u64,
                                                                    );
                                                                }
                                                                _ => {
                                                                    status = -(31 as i32);
                                                                    current_block = 3567786063977906875;
                                                                    break;
                                                                }
                                                            }
                                                        }
                                                        match current_block {
                                                            3567786063977906875 => {}
                                                            _ => {
                                                                if (*p).error != 0 || pc != 0x30cff0 as u64 {
                                                                    status = -(32 as i32);
                                                                    current_block = 3567786063977906875;
                                                                } else {
                                                                    if produce_prefix == 4 as u32 {
                                                                        let mut exits: u32 = 0
                                                                            as u32;
                                                                        steps = 0 as u32;
                                                                        loop {
                                                                            if !((*p).error == 0
                                                                                && {
                                                                                    let fresh4 = steps;
                                                                                    steps = steps.wrapping_add(1);
                                                                                    fresh4
                                                                                        < 1000000 as i32 as u32
                                                                                })
                                                                            {
                                                                                current_block = 6769091001683733221;
                                                                                break;
                                                                            }
                                                                            if pc == 0x321d4c as u64
                                                                                && {
                                                                                    exits = exits.wrapping_add(1);
                                                                                    exits == 6 as u32
                                                                                }
                                                                            {
                                                                                current_block = 6769091001683733221;
                                                                                break;
                                                                            }
                                                                            match pc {
                                                                                3198960 => {
                                                                                    pc = temari_spc_skr1_cipher_30cff0(p, 
                                                                                        &raw mut regs as *mut u64,
                                                                                        module,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                    );
                                                                                }
                                                                                3283739 => {
                                                                                    pc = temari_spc_skr1_cipher_321b1b(p, 
                                                                                        &raw mut regs as *mut u64,
                                                                                        module,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                    );
                                                                                }
                                                                                3284300 => {
                                                                                    pc = temari_spc_skr1_cipher_321d4c(p, 
                                                                                        &raw mut regs as *mut u64,
                                                                                        module,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                        0 as u64,
                                                                                    );
                                                                                }
                                                                                _ => {
                                                                                    status = -(33 as i32);
                                                                                    current_block = 3567786063977906875;
                                                                                    break;
                                                                                }
                                                                            }
                                                                        }
                                                                        match current_block {
                                                                            3567786063977906875 => {}
                                                                            _ => {
                                                                                if (*p).error != 0 || pc != 0x321d4c as u64
                                                                                    || exits != 6 as u32
                                                                                {
                                                                                    status = -(34 as i32);
                                                                                    current_block = 3567786063977906875;
                                                                                } else {
                                                                                    current_block = 14213571897897081603;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        current_block = 14213571897897081603;
                                                                    }
                                                                    match current_block {
                                                                        3567786063977906875 => {}
                                                                        _ => {
                                                                            if produce_prefix == 4 as u32 {
                                                                                steps = 0 as u32;
                                                                                loop {
                                                                                    if !(pc != 0x3220c6 as u64 && (*p).error == 0
                                                                                        && {
                                                                                            let fresh5 = steps;
                                                                                            steps = steps.wrapping_add(1);
                                                                                            fresh5 < 1000 as u32
                                                                                        })
                                                                                    {
                                                                                        current_block = 15865850526157052816;
                                                                                        break;
                                                                                    }
                                                                                    match pc {
                                                                                        3284300 => {
                                                                                            pc = temari_spc_skr1_tail_321d4c(p, 
                                                                                                &raw mut regs as *mut u64,
                                                                                                module,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                            );
                                                                                        }
                                                                                        3284375 => {
                                                                                            pc = temari_spc_skr1_tail_321d97(p, 
                                                                                                &raw mut regs as *mut u64,
                                                                                                module,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                            );
                                                                                        }
                                                                                        3284783 => {
                                                                                            pc = temari_spc_skr1_tail_321f2f(p, 
                                                                                                &raw mut regs as *mut u64,
                                                                                                module,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                            );
                                                                                        }
                                                                                        3285054 => {
                                                                                            pc = temari_spc_skr1_tail_32203e(p, 
                                                                                                &raw mut regs as *mut u64,
                                                                                                module,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                            );
                                                                                        }
                                                                                        3285106 => {
                                                                                            pc = temari_spc_skr1_tail_322072(p, 
                                                                                                &raw mut regs as *mut u64,
                                                                                                module,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                                0 as u64,
                                                                                            );
                                                                                        }
                                                                                        _ => {
                                                                                            status = -(35 as i32);
                                                                                            current_block = 3567786063977906875;
                                                                                            break;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                match current_block {
                                                                                    3567786063977906875 => {}
                                                                                    _ => {
                                                                                        if (*p).error != 0 || pc != 0x3220c6 as u64 {
                                                                                            status = -(36 as i32);
                                                                                        } else {
                                                                                            let mut iv_source: u64 = prefix_read_sized::<8>(p,
                                                                                                    frame.wrapping_sub(0x9a8 as u64))
                                                                                                .wrapping_add(0x9f9eebc3f38b4303 as u64);
                                                                                            let mut i_5: u32 = 0 as u32;
                                                                                            while i_5 < 16 as u32 {
                                                                                                wire112[i_5 as usize] = (prefix_read_sized::<1>(p,
                                                                                                    iv_source.wrapping_add(i_5 as u64)) as u8 as i32
                                                                                                    ^ 0x32 as i32) as u8;
                                                                                                i_5 = i_5.wrapping_add(1);
                                                                                            }
                                                                                            let mut i_6: u32 = 0 as u32;
                                                                                            while i_6 < 96 as u32 {
                                                                                                wire112[(16 as u32).wrapping_add(i_6)
                                                                                                    as usize] = (prefix_read_sized::<1>(p,
                                                                                                    heap.wrapping_add(i_6 as u64)) as u8 as i32
                                                                                                    ^ 0x32 as i32) as u8;
                                                                                                i_6 = i_6.wrapping_add(1);
                                                                                            }
                                                                                            if (*p).error != 0
                                                                                                || memcmp(
                                                                                                    &raw mut wire112 as *mut u8
                                                                                                        as *const ::core::ffi::c_void,
                                                                                                    logical_iv as *const ::core::ffi::c_void,
                                                                                                    16 as usize,
                                                                                                ) != 0
                                                                                            {
                                                                                                status = -(37 as i32);
                                                                                            } else {
                                                                                                memcpy(
                                                                                                    output as *mut ::core::ffi::c_void,
                                                                                                    &raw mut wire112 as *mut u8
                                                                                                        as *const ::core::ffi::c_void,
                                                                                                    112 as usize,
                                                                                                );
                                                                                            }
                                                                                        }
                                                                                        current_block = 3567786063977906875;
                                                                                    }
                                                                                }
                                                                            } else {
                                                                                current_block = 7691437699156076306;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        current_block = 7691437699156076306;
                                                    }
                                                    match current_block {
                                                        3567786063977906875 => {}
                                                        _ => {
                                                            let mut codec_seed: [u8; 8] = [0; 8];
                                                            let mut decode: [u8; 256] = [0; 256];
                                                            let mut known: [u8; 256] = [
                                                                0 as i32 as u8,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                                0,
                                                            ];
                                                            let mut logical: [u8; 16] = [0; 16];
                                                            let mut bank: u64 = prefix_read_sized::<8>(p,
                                                                frame.wrapping_sub(0x138 as u64));
                                                            codec_seed[0 as i32 as usize] = prefix_read_sized::<1>(p,
                                                                bank.wrapping_add(5163 as u64)) as u8;
                                                            codec_seed[1 as i32 as usize] = prefix_read_sized::<1>(p,
                                                                bank.wrapping_add(4632 as u64)) as u8;
                                                            codec_seed[2 as i32 as usize] = prefix_read_sized::<1>(p,
                                                                bank.wrapping_add(4101 as u64)) as u8;
                                                            codec_seed[3 as i32 as usize] = prefix_read_sized::<1>(p,
                                                                bank.wrapping_add(3570 as u64)) as u8;
                                                            codec_seed[4 as i32 as usize] = prefix_read_sized::<1>(p,
                                                                bank.wrapping_add(3039 as u64)) as u8;
                                                            codec_seed[5 as i32 as usize] = prefix_read_sized::<1>(p,
                                                                bank.wrapping_add(2508 as u64)) as u8;
                                                            codec_seed[6 as i32 as usize] = prefix_read_sized::<1>(p,
                                                                bank.wrapping_add(1977 as u64)) as u8;
                                                            codec_seed[7 as i32 as usize] = prefix_read_sized::<1>(p,
                                                                bank.wrapping_add(1446 as u64)) as u8;
                                                            let mut ordinal: u32 = 0
                                                                as u32;
                                                            loop {
                                                                if !(ordinal < 256 as u32) {
                                                                    current_block = 13248451910331262820;
                                                                    break;
                                                                }
                                                                let mut value_0: u8 = 50 as u8;
                                                                let mut bit: u32 = 0 as u32;
                                                                while bit < 8 as u32 {
                                                                    if ordinal >> bit & 1 as u32 != 0 {
                                                                        value_0 = (value_0 as i32
                                                                            ^ (codec_seed[bit as usize] as i32
                                                                                ^ 50 as i32)) as u8;
                                                                    }
                                                                    bit = bit.wrapping_add(1);
                                                                }
                                                                if known[value_0 as usize] != 0 {
                                                                    status = -(11 as i32);
                                                                    current_block = 3740298949510931705;
                                                                    break;
                                                                } else {
                                                                    known[value_0 as usize] = 1 as u8;
                                                                    decode[value_0 as usize] = ordinal as u8;
                                                                    ordinal = ordinal.wrapping_add(1);
                                                                }
                                                            }
                                                            match current_block {
                                                                13248451910331262820 => {
                                                                    logical[0 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(2860 as u64)) as u8 as usize];
                                                                    logical[1 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(4233 as u64)) as u8 as usize];
                                                                    logical[2 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(1798 as u64)) as u8 as usize];
                                                                    logical[3 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(3171 as u64)) as u8 as usize];
                                                                    logical[4 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(736 as u64)) as u8 as usize];
                                                                    logical[5 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(2109 as u64)) as u8 as usize];
                                                                    logical[6 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(5826 as u64)) as u8 as usize];
                                                                    logical[7 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(1047 as u64)) as u8 as usize];
                                                                    logical[8 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(4764 as u64)) as u8 as usize];
                                                                    logical[9 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(2329 as u64)) as u8 as usize];
                                                                    logical[10 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(3702 as u64)) as u8 as usize];
                                                                    logical[11 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(1267 as u64)) as u8 as usize];
                                                                    logical[12 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(2640 as u64)) as u8 as usize];
                                                                    logical[13 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(205 as u64)) as u8 as usize];
                                                                    logical[14 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(1578 as u64)) as u8 as usize];
                                                                    logical[15 as i32 as usize] = decode[prefix_read_sized::<1>(p,
                                                                        bank.wrapping_add(5295 as u64)) as u8 as usize];
                                                                    if (*p).error == 0 {
                                                                        memcpy(
                                                                            output as *mut ::core::ffi::c_void,
                                                                            &raw mut logical as *mut u8
                                                                                as *const ::core::ffi::c_void,
                                                                            16 as usize,
                                                                        );
                                                                    }
                                                                }
                                                                _ => {}
                                                            }
                                                            prefix_clear(p, 
                                                                &raw mut codec_seed as *mut u8
                                                                    as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<[u8; 8]>() as usize,
                                                            );
                                                            prefix_clear(p, 
                                                                &raw mut decode as *mut u8 as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<[u8; 256]>() as usize,
                                                            );
                                                            prefix_clear(p, 
                                                                &raw mut known as *mut u8 as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<[u8; 256]>() as usize,
                                                            );
                                                            prefix_clear(p, 
                                                                &raw mut logical as *mut u8
                                                                    as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<[u8; 16]>() as usize,
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        memcpy(
                                            output as *mut ::core::ffi::c_void,
                                            (&raw mut (*p).heap_bytes as *mut u8)
                                                .offset(0x20000 as i32 as isize)
                                                as *const ::core::ffi::c_void,
                                            128 as usize,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if (*p).error != 0 {
        status = -(20 as i32) - (*p).error as i32;
    }
    prefix_clear(p, 
        &raw mut wire112 as *mut u8 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[u8; 112]>() as usize,
    );
    prefix_clear(p, 
        &raw mut regs as *mut u64 as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[u64; 50]>() as usize,
    );
    prefix_clear(p, 
        p as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<prefix_context>() as usize,
    );
    free(p as *mut ::core::ffi::c_void);
    return status;
}
pub(crate) unsafe fn temari_spc_prefix_material128(
    mut modulus: *const u8,
    mut suffix: *const u8,
    mut r1: *const u8,
    mut r2: *const u8,
    mut integrity: *const u8,
    mut identifier: *const u8,
    mut working: *const u8,
    mut output: *mut u8,
) -> i32 {
    return prefix_execute(
        modulus,
        suffix,
        r1,
        r2,
        integrity,
        identifier,
        working,
        output,
        0x100000000 as u64,
        0x520030000000 as u64,
        0x580010000000 as u64,
        0 as u32,
        0 as u32,
        ::core::ptr::null::<u8>(),
    );
}
pub(crate) unsafe fn temari_spc_sk_r1_prefix16(
    mut modulus: *const u8,
    mut suffix: *const u8,
    mut r1: *const u8,
    mut r2: *const u8,
    mut integrity: *const u8,
    mut identifier: *const u8,
    mut working: *const u8,
    mut output: *mut u8,
) -> i32 {
    return prefix_execute(
        modulus,
        suffix,
        r1,
        r2,
        integrity,
        identifier,
        working,
        output,
        0x100000000 as u64,
        0x520030000000 as u64,
        0x580010000000 as u64,
        0 as u32,
        1 as u32,
        ::core::ptr::null::<u8>(),
    );
}
pub(crate) unsafe fn temari_spc_skr1_wire112(
    mut modulus: *const u8,
    mut suffix: *const u8,
    mut r1: *const u8,
    mut r2: *const u8,
    mut integrity: *const u8,
    mut identifier: *const u8,
    mut working: *const u8,
    mut iv: *const u8,
    mut output: *mut u8,
) -> i32 {
    return prefix_execute(
        modulus,
        suffix,
        r1,
        r2,
        integrity,
        identifier,
        working,
        output,
        0x100000000 as u64,
        0x520030000000 as u64,
        0x580010000000 as u64,
        0 as u32,
        4 as u32,
        iv,
    );
}
