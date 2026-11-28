//! Request tables and complete body from three source spans of one exchange.
use super::sap_request_tables::SapRequestTables;

const MATERIAL_BASIS: [u8; 16] = [
    0x2b, 0x19, 0xce, 0x5e, 0x1d, 0xd3, 0x39, 0xcf, 0x20, 0x34, 0x92, 0x82, 0xb3, 0x29, 0x6b, 0x54,
];

/// Apply the immutable code-derived XOR basis to the sixteen-byte material source.
/// This retains the historical table-construction basis of the CBC IV.
pub fn prepare_sap_request_parameter_material(source: &[u8; 16]) -> [u8; 16] {
    std::array::from_fn(|i| source[i] ^ MATERIAL_BASIS[i])
}

/// Derive all request-table construction parameters from owned logical inputs.
///
/// The raw body source, auxiliary source and material source must belong to the
/// same exchange. This composes body normalization/feedback, auxiliary preparation,
/// material preparation, all three mixer loops and scalar parameter conversion.
/// It uses no original executable, original addresses or captured state. Returns
/// `None` if the normalized indices exceed the original byte domain. Source
/// generation and account provisioning are separate stages; this does not
/// authenticate or serialize a request.
pub fn derive_sap_request_table_parameters_from_sources(
    body_source: &[u8; 48],
    auxiliary_source: &[u8; 16],
    material_source: &[u8; 16],
) -> Option<([u8; 8], [u32; 7], [u32; 3])> {
    let (prepared, feedback) =
        super::sap_request_body::prepare_sap_first_request_body_with_state(body_source);
    let auxiliary =
        super::sap_request_auxiliary::derive_sap_request_auxiliary_words(auxiliary_source);
    let material = prepare_sap_request_parameter_material(material_source);
    let first_bytes = [prepared[0], prepared[1]];
    let mixed = super::sap_request_parameter_mixer::mix_sap_request_parameter_state(
        *feedback.expose(),
        &first_bytes,
        &material,
    );
    super::sap_request_parameters::derive_sap_request_table_parameters(&mixed, &auxiliary)
}

/// Construct all eight request tables from one exchange's three source spans.
/// This has the same source-coherence and scope limits as the parameter function.
pub fn derive_sap_request_tables_from_sources(
    body_source: &[u8; 48],
    auxiliary_source: &[u8; 16],
    material_source: &[u8; 16],
) -> Option<SapRequestTables> {
    let (indices, masks, last) = derive_sap_request_table_parameters_from_sources(
        body_source,
        auxiliary_source,
        material_source,
    )?;
    Some(super::sap_request_tables::build_sap_request_tables(
        &indices, &masks, &last,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn material_preparation_matches_fresh_original_transfers() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_material_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 64);
        for case in cases.as_array().unwrap() {
            let input =
                std::array::from_fn(|i| u8::try_from(case["input"][i].as_u64().unwrap()).unwrap());
            let expected =
                std::array::from_fn(|i| u8::try_from(case["output"][i].as_u64().unwrap()).unwrap());
            assert_eq!(prepare_sap_request_parameter_material(&input), expected);
        }
    }
    #[test]
    fn complete_request_table_pipeline_matches_all_fresh_original_words() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_source_to_tables_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                    .collect()
            };
            let body = bytes("raw_body");
            let auxiliary = bytes("auxiliary_source");
            let material = bytes("material_source");
            let tables = derive_sap_request_tables_from_sources(
                body.as_slice().try_into().unwrap(),
                auxiliary.as_slice().try_into().unwrap(),
                material.as_slice().try_into().unwrap(),
            )
            .unwrap();
            for (t, actual) in tables.expose().iter().enumerate() {
                let expected: Vec<u32> = case["tables"][t]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u32::try_from(v.as_u64().unwrap()).unwrap())
                    .collect();
                assert_eq!(actual.as_slice(), expected);
            }
        }
    }
}

/// Process all three body blocks, returning the historical pre-wire-XOR form.
///
/// The auxiliary source is affine encoded AES-128 key material; the material
/// source is the CBC IV. All spans must belong to the same exchange. This does
/// not assemble a provisioning request or prove service acceptance. The optional
/// return type is retained for API compatibility; fixed-size CBC always succeeds.
pub fn transform_sap_first_request_body_from_sources(
    body_source: &[u8; 48],
    auxiliary_source: &[u8; 16],
    material_source: &[u8; 16],
) -> Option<[u8; 48]> {
    let mut body =
        build_sap_first_request_body_from_sources(body_source, auxiliary_source, material_source)?;
    super::sap_request_body::encode_sap_first_request_body(&mut body);
    Some(body)
}

/// Build the 48-byte wire body with AES-128-CBC and no padding.
///
/// Undo the raw-record and auxiliary-source affine basis (23*x+98 modulo
/// 256) before encryption. The material source supplies the unencoded IV.
/// This preserves all three full blocks and does not assemble the surrounding
/// request. The optional return type is retained for API compatibility.
pub fn build_sap_first_request_body_from_sources(
    body_source: &[u8; 48],
    auxiliary_source: &[u8; 16],
    material_source: &[u8; 16],
) -> Option<[u8; 48]> {
    use aes::cipher::{BlockCipherEncrypt, KeyInit};
    let decode = |value: u8| value.wrapping_mul(167).wrapping_add(18);
    let key = auxiliary_source.map(decode);
    let cipher = aes::Aes128::new_from_slice(&key).expect("AES-128 key");
    let mut body = body_source.map(decode);
    let mut chain = *material_source;
    for block in body.chunks_exact_mut(16) {
        for (value, previous) in block.iter_mut().zip(chain) {
            *value ^= previous;
        }
        cipher.encrypt_block((block).try_into().expect("complete AES block"));
        chain.copy_from_slice(block);
    }
    Some(body)
}

#[cfg(test)]
mod body_tests {
    use super::*;
    #[test]
    fn complete_body_matches_fresh_original_three_block_and_wire_outputs() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_source_to_wire_body_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            fn bytes<const N: usize>(value: &serde_json::Value) -> [u8; N] {
                assert_eq!(value.as_array().unwrap().len(), N);
                std::array::from_fn(|i| u8::try_from(value[i].as_u64().unwrap()).unwrap())
            }
            let body = bytes(&case["raw_body"]);
            let auxiliary = bytes(&case["auxiliary_source"]);
            let material = bytes(&case["material_source"]);
            assert_eq!(
                transform_sap_first_request_body_from_sources(&body, &auxiliary, &material),
                Some(bytes(&case["transformed_body"]))
            );
            assert_eq!(
                build_sap_first_request_body_from_sources(&body, &auxiliary, &material),
                Some(bytes(&case["wire_body"]))
            );
        }
    }
}

#[cfg(test)]
mod coherent_body_tests {
    #[test]
    fn standard_cbc_matches_coherent_original_generator_wire_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_coherent_generator_wire_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            fn bytes<const N: usize>(value: &serde_json::Value) -> [u8; N] {
                assert_eq!(value.as_array().unwrap().len(), N);
                std::array::from_fn(|i| u8::try_from(value[i].as_u64().unwrap()).unwrap())
            }
            let raw = bytes(&case["raw_record"]);
            let third: [u8; 16] = bytes(&case["third_generated"]);
            let auxiliary = third.map(|v| v.wrapping_mul(23).wrapping_add(98));
            let iv = bytes(&case["fourth_generated"]);
            assert_eq!(
                super::build_sap_first_request_body_from_sources(&raw, &auxiliary, &iv),
                Some(bytes(&case["wire_body"]))
            );
        }
    }
}
