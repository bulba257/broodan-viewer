use brudan_import::{load,Scene,Vertex,Mesh,Texture,Material};
use brudan_export::export_scene;
use std::{fs,path::PathBuf};
fn triangle()->Scene{
 let vertices=[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]].iter().enumerate().map(|(i,p)|Vertex{position:*p,normal:[0.,0.,1.],uv:[[0.,0.],[1.,0.],[0.,1.]][i]}).collect();
 Scene{meshes:vec![Mesh{name:"Трикутник #1".into(),vertices,indices:vec![0,1,2],material:0}],materials:vec![Material{name:"Red \"surface\" # test".into(),color:[0.5,0.75,1.,0.875],texture:Some(0)}],textures:vec![Texture{name:"t/../xyz.png".into(),width:2,height:2,rgba:vec![255,0,0,255,0,255,0,128,0,0,255,255,255,255,255,255]}],bounds:[[0.,0.,0.],[1.,1.,0.]]}
}
fn dir(label:&str)->PathBuf{let p=std::env::temp_dir().join(format!("brudan_export_{}_{}_{}",std::process::id(),label,std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();p}
#[test]fn all_formats_roundtrip(){let d=dir("roundtrip");let src=triangle();for ext in ["glb","gltf","obj"]{
 let target=d.join(format!("Тест sample.{ext}"));export_scene(&target,&src).unwrap();let imported=load(&target).unwrap();
 assert_eq!(imported.meshes.len(),1,"{ext}");assert_eq!(imported.meshes[0].indices.len(),3);
 assert_eq!(imported.bounds,src.bounds,"{ext}: bounds");
 let m=&imported.materials[imported.meshes[0].material];assert!(m.texture.is_some(),"{ext}: lost texture");
 assert_eq!(imported.textures[m.texture.unwrap()].rgba,src.textures[0].rgba,"{ext}: texture data");
 for k in 0..4{assert!((src.materials[0].color[k]-m.color[k]).abs()<0.001,"{ext}: material {m:?}")}
 for v in &imported.meshes[0].vertices{let wanted=src.meshes[0].vertices.iter().find(|p|p.position==v.position).unwrap();
 assert_eq!(v.uv,wanted.uv,"{ext}: UVs");assert_eq!(v.normal,wanted.normal,"{ext}: normals");}
 }fs::remove_dir_all(&d).unwrap();}
#[test]fn failed_conversion_keeps_existing_content(){let d=dir("keep");let target=d.join("keep.glb");fs::write(&target,b"keep").unwrap();let mut src=triangle();src.meshes[0].indices[1]=42;assert!(export_scene(&target,&src).is_err());assert_eq!(fs::read(&target).unwrap(),b"keep");fs::remove_dir_all(d).unwrap();}
#[test]fn unknown_extension_never_written(){let d=dir("ext");let target=d.join("model.fbx");assert!(export_scene(&target,&triangle()).is_err());assert!(!target.exists());fs::remove_dir_all(d).unwrap();}
