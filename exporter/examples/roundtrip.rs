//! Developer-only verification utility; not installed with the viewer.
use std::{path::PathBuf,fs};
fn main()->Result<(),String>{let mut a=std::env::args_os().skip(1);let input=PathBuf::from(a.next().ok_or("input")?);let output=PathBuf::from(a.next().ok_or("choose a separate output file")?);if output.exists(){return Err("test utility never overwrites a file".into())}
 let source=brudan_import::load(&input)?;let a=source.meshes.iter().map(|m|m.indices.len()/3).sum::<usize>();let textures=source.textures.len();let meshes=source.meshes.len();let b=source.bounds;
 brudan_export::export_scene(&output,&source)?;drop(source);let reload=brudan_import::load(&output)?;let c=reload.meshes.iter().map(|m|m.indices.len()/3).sum::<usize>();
 println!("meshes {} → {}; tris {} → {}; texture count {} → {}; output {} bytes; bounds {:?} → {:?}",meshes,reload.meshes.len(),a,c,textures,reload.textures.len(),fs::metadata(&output).unwrap().len(),b,reload.bounds);
 if a!=c||b!=reload.bounds||textures!=reload.textures.len(){return Err("roundtrip mismatch".into())}Ok(())}
