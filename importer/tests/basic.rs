use std::path::{Path,PathBuf};
fn path(n:&str)->PathBuf{Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(n)}
#[test] fn obj_mtl_with_image(){
 let s=brudan_import::load(&path("tri.obj")).unwrap();assert_eq!(s.meshes.len(),1);
 assert_eq!(s.bounds,[[0.,0.,0.],[1.,1.,0.]]);
 let m=&s.meshes[0];assert_eq!(m.indices.len(),3);let mat=&s.materials[m.material];assert_eq!(mat.name,"Paper");
 let t=&s.textures[mat.texture.unwrap()];assert_eq!((t.width,t.height),(2,2));assert_eq!(&t.rgba[..4],[255,0,0,255]);
 assert_eq!(m.vertices.iter().find(|v|v.position==[0.,0.,0.]).unwrap().uv,[0.,0.]);
}
#[test] fn gltf_transformed_mirrored_triangle(){
 for f in ["tri.gltf","inline.gltf","tri.glb"]{
 let s=brudan_import::load(&path(f)).unwrap();assert_eq!(s.meshes.len(),1);
 assert_eq!(s.bounds,[[2.,4.,5.],[3.,6.,5.]]);
 let m=&s.meshes[0];let mat=&s.materials[m.material];assert_eq!(m.indices,[0,2,1]);assert_eq!(mat.color,[1.,0.5,1.,1.]);
 assert_eq!(s.textures[mat.texture.unwrap()].rgba[..4],[255,0,0,255]);
 assert!(m.vertices.iter().all(|v|v.normal[2]>0.99));
 }}
#[test] fn unsupported_and_missing(){assert!(brudan_import::load(&path("missing.blend")).is_err());assert!(brudan_import::load(&path("missing.fbx")).is_err());}
#[test] fn ascii_fbx_external_image(){
 let s=brudan_import::load(&path("tri_ascii.fbx")).unwrap();
 assert_eq!(s.meshes.len(),1);assert_eq!(s.meshes[0].indices.len(),3);
 let tex=s.materials[s.meshes[0].material].texture.unwrap();assert_eq!(&s.textures[tex].rgba[..4],[255,0,0,255]);
 assert_eq!(s.bounds,[[2.,3.,-4.],[3.,4.,-4.]]);
}
