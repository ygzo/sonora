//! Rust protocol arithmetic with owned, bounded workspaces.
#[cfg(not(all(target_pointer_width="64",target_endian="little")))]
compile_error!("The recovered native profile requires a 64-bit little-endian target");
mod memory;
mod identifier;
mod source64;
mod core_tables;
mod material_runtime;
mod material_kernel;
mod retained_runtime;
mod retained_kernel;
mod outer_runtime;
mod outer_kernel;
mod field15;
mod forward_runtime;
mod forward_kernel;
mod payload_runtime;
mod payload_kernel;
mod prefix;
pub fn identifier_field20(input:&[u8;20])->Result<[u8;20],i32>{
 let mut output=[0;20];let status=unsafe{identifier::temari_spc_identifier_field20(input.as_ptr(),output.as_mut_ptr())};
 if status==0{Ok(output)}else{Err(status)}
}
pub fn process_source64(input:&[u8;64])->Result<[u8;64],i32>{
 let mut output=[0;64];let status=unsafe{source64::temari_spc_process_source64(input.as_ptr(),output.as_mut_ptr())};
 if status==0{Ok(output)}else{Err(status)}
}

/// Transform a supported logical material span with private owned scratch state.
pub fn transform_material<const N:usize>(input:&[u8;N])->Result<[u8;N],i32>{
 if ![16,32,48].contains(&N){return Err(-1)}
 let mut output=[0;N];let status=unsafe{material_runtime::temari_spc_material_encrypt(input.as_ptr(),N,output.as_mut_ptr())};
 if status==0{Ok(output)}else{Err(status)}
}

/// Transform two retained-state blocks with an isolated workspace.
pub fn retained_pair16(first:&[u8;16], second:&[u8;16])->Result<[u8;16],i32>{
 let mut output=[0;16];let status=unsafe{retained_runtime::temari_ckc_retained16(first.as_ptr(),second.as_ptr(),output.as_mut_ptr())};
 if status==0{Ok(output)}else{Err(status)}
}

pub fn outer_key16(input:&[u8;16])->Result<[u8;16],i32>{
 let mut output=[0;16];let code=unsafe{outer_runtime::temari_spc_outer_key16(input.as_ptr(),output.as_mut_ptr())};if code==0{Ok(output)}else{Err(code)}
}

pub fn process_field80(input:&[u8;80], parameter:Option<&[u8;16]>)->Result<[u8;80],i32>{
 let mut output=[0;80];let code=unsafe{field15::temari_spc_field15_process80(input.as_ptr(),parameter.map_or(std::ptr::null(),|p|p.as_ptr()),output.as_mut_ptr())};if code==0{Ok(output)}else{Err(code)}
}

pub fn forward16(digest:&[u8;16],retained:&[u8;16])->Result<[u8;16],i32>{let mut output=[0;16];let status=unsafe{forward_runtime::temari_ckc_forward16(digest.as_ptr(),retained.as_ptr(),output.as_mut_ptr())};if status==0{Ok(output)}else{Err(status)}}

pub fn payload16(digest:&[u8;16],retained:&[u8;16],iv:&[u8;16],cipher:&[u8;16])->Result<[u8;16],i32>{let mut output=[0;16];let status=unsafe{payload_runtime::temari_ckc_payload_block16(digest.as_ptr(),retained.as_ptr(),iv.as_ptr(),cipher.as_ptr(),output.as_mut_ptr())};if status==0{Ok(output)}else{Err(status)}}

/// Logical inputs consumed by the owned SPC material profile.
#[derive(Clone,Copy)]
pub struct PrefixInputs<'a>{pub modulus:&'a[u8;256],pub certificate_suffix:&'a[u8;32],pub r1_prefix:&'a[u8;44],pub r2_prefix:&'a[u8;21],pub integrity:&'a[u8;16],pub identifier:&'a[u8;20],pub processed_working:&'a[u8;16]}
pub fn prefix_material128(i:&PrefixInputs<'_>)->Result<[u8;128],i32>{let mut o=[0;128];let s=unsafe{prefix::temari_spc_prefix_material128(i.modulus.as_ptr(),i.certificate_suffix.as_ptr(),i.r1_prefix.as_ptr(),i.r2_prefix.as_ptr(),i.integrity.as_ptr(),i.identifier.as_ptr(),i.processed_working.as_ptr(),o.as_mut_ptr())};if s==0{Ok(o)}else{Err(s)}}
pub fn sk_r1_prefix16(i:&PrefixInputs<'_>)->Result<[u8;16],i32>{let mut o=[0;16];let s=unsafe{prefix::temari_spc_sk_r1_prefix16(i.modulus.as_ptr(),i.certificate_suffix.as_ptr(),i.r1_prefix.as_ptr(),i.r2_prefix.as_ptr(),i.integrity.as_ptr(),i.identifier.as_ptr(),i.processed_working.as_ptr(),o.as_mut_ptr())};if s==0{Ok(o)}else{Err(s)}}
pub fn sk_r1_wire112(i:&PrefixInputs<'_>,iv:&[u8;16])->Result<[u8;112],i32>{let mut o=[0;112];let s=unsafe{prefix::temari_spc_skr1_wire112(i.modulus.as_ptr(),i.certificate_suffix.as_ptr(),i.r1_prefix.as_ptr(),i.r2_prefix.as_ptr(),i.integrity.as_ptr(),i.identifier.as_ptr(),i.processed_working.as_ptr(),iv.as_ptr(),o.as_mut_ptr())};if s==0{Ok(o)}else{Err(s)}}

#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn identifier_matches_original_binary_vectors(){
  let v=include_bytes!("fixtures/spc_identifier_field_synthetic.bin");assert_eq!(&v[..8],b"TMSPIF1\0");assert_eq!(u32::from_le_bytes(v[8..12].try_into().unwrap()),19);
  for r in v[12..].chunks_exact(40){assert_eq!(identifier_field20(r[..20].try_into().unwrap()).unwrap().as_slice(),&r[20..]);}
 }
 #[test] fn source_matches_original_binary_vectors(){
  let v=include_bytes!("fixtures/spc_source64_synthetic.bin");assert_eq!(&v[..8],b"TMSRC641");assert_eq!(u32::from_le_bytes(v[8..12].try_into().unwrap()),32);
  for r in v[12..].chunks_exact(128){assert_eq!(process_source64(r[..64].try_into().unwrap()).unwrap().as_slice(),&r[64..]);}
 }
 #[test] fn parallel_workspaces_remain_isolated(){std::thread::scope(|s|{for _ in 0..4{s.spawn(||{identifier_matches_original_binary_vectors();source_matches_original_binary_vectors();material_matches_all_original_binary_vectors();retained_matches_original_binary_vectors();outer_key_matches_original_binary_vectors();});}});}
 #[test]fn material_matches_all_original_binary_vectors(){
  let mut rows=include_bytes!("fixtures/spc_material_transform_synthetic.bin").as_slice();let mut count=0;
  while !rows.is_empty(){let n=u32::from_be_bytes(rows[..4].try_into().unwrap()) as usize;let input=&rows[4..4+n];let expected=&rows[4+n..4+2*n];
   let result=match n{16=>transform_material::<16>(input.try_into().unwrap()).unwrap().to_vec(),32=>transform_material::<32>(input.try_into().unwrap()).unwrap().to_vec(),48=>transform_material::<48>(input.try_into().unwrap()).unwrap().to_vec(),_=>panic!("unsupported fixture width")};
   assert_eq!(result,expected);rows=&rows[4+2*n..];count+=1;
  }assert_eq!(count,96);
 }
 #[test]fn material_rejects_unsupported_width(){assert_eq!(transform_material(&[0;17]),Err(-1));}

 #[test]fn retained_matches_original_binary_vectors(){
  let rows=include_bytes!("fixtures/ckc_retained_synthetic.bin");assert_eq!(rows.len(),35*48);
  for r in rows.chunks_exact(48){assert_eq!(retained_pair16(r[..16].try_into().unwrap(),r[16..32].try_into().unwrap()).unwrap().as_slice(),&r[32..]);}
 }
 #[test]fn preinitialized_rw_equals_original_writes(){
  let mut expected=vec![0;170020];expected[..155096].copy_from_slice(include_bytes!("data/core-rw_data.bin"));
  for record in include_bytes!("data/material-bindings.bin").chunks_exact(16){let address=u64::from_le_bytes(record[..8].try_into().unwrap());let value=u64::from_le_bytes(record[8..].try_into().unwrap());let offset=usize::try_from(address-4301705216).unwrap();assert!(offset+8<=expected.len());for n in 0..8{expected[offset+n]=(value>>(8*n)) as u8;}}
  assert_eq!(expected.as_slice(),&core_tables::relocated_rw);
 }

 #[test]fn outer_key_matches_original_binary_vectors(){let rows=include_bytes!("fixtures/spc_outer_key_transform_synthetic.bin");assert_eq!(rows.len(),32*32);for r in rows.chunks_exact(32){assert_eq!(outer_key16(r[..16].try_into().unwrap()).unwrap().as_slice(),&r[16..]);}}
 #[test]fn outer_loader_masks_preserve_unknown_holes(){
  let mut expected=vec![0u8;170020];let mut known=vec![0u8;170020];
  for r in include_bytes!("data/outer-bindings.bin").chunks_exact(16){let address=u64::from_le_bytes(r[..8].try_into().unwrap());let value=u64::from_le_bytes(r[8..].try_into().unwrap());let off=(address-4301705216) as usize;assert!(off+8<=expected.len());for n in 0..8{expected[off+n]=(value>>(8*n)) as u8;known[off+n]=1;}}
  let mut actual=vec![0;170020];let mut actual_known=vec![0;170020];
  outer_runtime::initialize_loader(actual.as_mut_slice().try_into().unwrap(),actual_known.as_mut_slice().try_into().unwrap());
  assert_eq!(actual,expected);assert_eq!(actual_known,known);assert!(actual_known.iter().any(|&v|v==0));
 }

 #[test]fn field80_matches_original_binary_vectors(){let rows=include_bytes!("fixtures/spc_field15_synthetic.bin");assert_eq!(&rows[..8],b"TMF15801");assert_eq!(u32::from_le_bytes(rows[8..12].try_into().unwrap()),48);for r in rows[12..].chunks_exact(176){assert_eq!(process_field80(r[..80].try_into().unwrap(),Some(r[80..96].try_into().unwrap())).unwrap().as_slice(),&r[96..]);}}
 #[test]fn field80_default_parameter_is_preserved(){let rows=include_bytes!("fixtures/spc_field15_synthetic.bin");for r in rows[12..].chunks_exact(176){let input=r[..80].try_into().unwrap();assert_eq!(process_field80(input,None),process_field80(input,Some(&field15::field15_default_parameter)));}}

}

#[cfg(test)]mod forward_tests{
 pub(super) fn verify(){for r in include_bytes!("fixtures/ckc_forward_synthetic.bin").chunks_exact(76){let digest=sha1_for_fixture(&r[..44]);assert_eq!(super::forward16(&digest,r[44..60].try_into().unwrap()).unwrap().as_slice(),&r[60..]);}}
 #[test]fn forward_matches_original_binary_vectors(){verify()}
 fn sha1_for_fixture(input:&[u8])->[u8;16]{use sha1::{Sha1,Digest};Sha1::digest(input)[..16].try_into().unwrap()}
}

#[cfg(test)]mod payload_tests{
 fn verify(){let rows=include_bytes!("fixtures/ckc_owned_consumer_synthetic.bin");assert_eq!(rows.len(),35*140);for r in rows.chunks_exact(140){assert_eq!(super::payload16(r[60..76].try_into().unwrap(),r[76..92].try_into().unwrap(),r[92..108].try_into().unwrap(),r[108..124].try_into().unwrap()).unwrap().as_slice(),&r[124..]);}}
 #[test]fn payload_matches_original_binary_vectors(){verify()}
 #[test]fn parallel_payload_and_forward_contexts_are_isolated(){let threads:Vec<_>=(0..4).map(|_|std::thread::spawn(||{verify();super::forward_tests::verify();})).collect();for t in threads{t.join().unwrap();}}
}

#[cfg(test)]mod prefix_tests{
 fn inputs(r:&[u8])->super::PrefixInputs<'_>{super::PrefixInputs{modulus:r[..256].try_into().unwrap(),certificate_suffix:r[256..288].try_into().unwrap(),r1_prefix:r[288..332].try_into().unwrap(),r2_prefix:r[332..353].try_into().unwrap(),integrity:r[353..369].try_into().unwrap(),identifier:r[369..389].try_into().unwrap(),processed_working:r[389..405].try_into().unwrap()}}
 #[test]fn prefix_material_matches_original_binary(){let data=include_bytes!("fixtures/spc_prefix_material_synthetic.bin");assert_eq!(data.len(),12+8*533);for r in data[12..].chunks_exact(533){assert_eq!(super::prefix_material128(&inputs(r)).unwrap().as_slice(),&r[405..]);}}
 #[test]fn sk_r1_prefix_matches_original_binary(){let data=include_bytes!("fixtures/spc_sk_r1_prefix_synthetic.bin");assert_eq!(data.len(),12+8*421);for r in data[12..].chunks_exact(421){assert_eq!(super::sk_r1_prefix16(&inputs(r)).unwrap().as_slice(),&r[405..]);}}
 #[test]fn sk_r1_wire_matches_original_binary(){let data=include_bytes!("fixtures/spc_sk_r1_wire_synthetic.bin");assert_eq!(data.len(),12+8*533);for r in data[12..].chunks_exact(533){assert_eq!(super::sk_r1_wire112(&inputs(r),r[405..421].try_into().unwrap()).unwrap().as_slice(),&r[421..]);}}
}

#[cfg(test)]
mod mapped_access_tests;
