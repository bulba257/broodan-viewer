//! Synchronous static-scene import. Coordinates: RH, Y up. Images/UVs: first row is top.
//! Every mesh is triangulated in world space. Library never writes the input or opens a network URL.
use std::{ffi::{CStr,CString}, os::raw::{c_char,c_int,c_void}, path::{Component,Path,PathBuf},ptr,slice,fs,io::Read};
#[derive(Debug,Default)]
pub struct Scene {pub meshes:Vec<Mesh>,pub materials:Vec<Material>,pub textures:Vec<Texture>,pub bounds:[[f32;3];2]}
#[derive(Debug,Clone,Default)]
pub struct Mesh {pub name:String,pub vertices:Vec<Vertex>,pub indices:Vec<u32>,pub material:usize}
#[repr(C)]
#[derive(Debug,Default,Clone,Copy)]
pub struct Vertex {pub position:[f32;3],pub normal:[f32;3],pub uv:[f32;2]}
#[derive(Debug,Clone,Default)]
pub struct Material {pub name:String,pub color:[f32;4],pub texture:Option<usize>}
#[derive(Debug,Clone,Default)]
pub struct Texture {pub name:String,pub width:u32,pub height:u32,pub rgba:Vec<u8>}
struct Job{root:PathBuf,scene:Scene,geometry_bytes:usize,texture_bytes:usize}
extern "C" {
 fn br_import(ctx:*mut c_void,name:*const c_char,bytes:*const u8,size:usize,kind:c_int,err:*mut c_char,cap:usize)->c_int;
 fn br_decode(bytes:*const u8,size:usize,x:*mut c_int,y:*mut c_int)->*mut u8;
 fn br_free(p:*mut c_void);fn br_alloc(n:usize)->*mut c_void;
}
fn read_bytes(path:&Path,limit:usize)->Result<Vec<u8>,String>{
 let f=fs::File::open(path).map_err(|e|e.to_string())?;
 let meta=f.metadata().map_err(|e|e.to_string())?;
 if !meta.is_file()||meta.len()>limit as u64{return Err("Not a regular file, or exceeds import size limit".into())}
 let mut v=Vec::new();v.try_reserve_exact(meta.len() as usize).map_err(|_|"Not enough memory")?;
 f.take(limit as u64+1).read_to_end(&mut v).map_err(|e|e.to_string())?;
 if v.len()>limit{return Err("Asset exceeds memory limit".into())}Ok(v)
}
fn relative(root:&Path,name:&str)->Option<PathBuf>{
 let name=name.replace('\\',"/");
 if name.contains(':')||name.starts_with('/')||name.contains('\0'){return None}
 let p=Path::new(&name);
 if !p.components().all(|c|matches!(c,Component::Normal(_)|Component::CurDir)){return None}
 let actual=root.join(p).canonicalize().ok()?;if !actual.starts_with(root){return None} Some(actual)
}
fn external(root:&Path,name:&str)->Option<PathBuf>{
 relative(root,name).or_else(||{
  // Exporters frequently store an author's absolute texture path; only consult the
  // same-named file INSIDE the chosen asset folder, never the recorded absolute path.
  let leaf=name.rsplit(&['/','\\'][..]).next()?;if leaf==name||leaf.is_empty(){None}else{relative(root,leaf)}
 })
}
unsafe fn string(p:*const c_char)->String {if p.is_null(){String::new()}else{CStr::from_ptr(p).to_string_lossy().into_owned()}}
#[no_mangle]
unsafe extern "C" fn br_external(ctx:*mut Job,p:*const c_char,n:usize,size:*mut usize)->*mut c_void{
 if p.is_null()||size.is_null()||n==0||n>32768{return ptr::null_mut()}
 let name=String::from_utf8_lossy(slice::from_raw_parts(p.cast(),n));
 let path=match external(&(*ctx).root,&name){Some(x)=>x,None=>return ptr::null_mut()};
 let v=match read_bytes(&path,512<<20){Ok(v)=>v,Err(_)=>return ptr::null_mut()};let out=br_alloc(v.len());
 if !out.is_null(){ptr::copy_nonoverlapping(v.as_ptr(),out.cast(),v.len());*size=v.len()}out
}
#[no_mangle]
unsafe extern "C" fn br_texture(ctx:*mut Job,n:*const c_char,p:*const u8,size:usize)->c_int{
 let j=&mut *ctx; if size>256<<20||j.scene.textures.len()>=16384||j.texture_bytes>=512<<20{return -1}
 let name=string(n);let data;let bytes=if !p.is_null()&&size>0{slice::from_raw_parts(p,size)}else{
 let path=match external(&j.root,&name){Some(x)=>x,None=>return -1};
 data=match read_bytes(&path,256<<20){Ok(x)=>x,Err(_)=>return -1};&data
 };
 let(mut w,mut h)=(0,0);let rgba=br_decode(bytes.as_ptr(),bytes.len(),&mut w,&mut h);if rgba.is_null(){return -1}
 let len=w as usize*h as usize*4;if j.texture_bytes+len>512<<20{br_free(rgba.cast());return -1}
 let mut dst=Vec::new();if dst.try_reserve_exact(len).is_err(){br_free(rgba.cast());return -1}
 dst.extend_from_slice(slice::from_raw_parts(rgba,len));br_free(rgba.cast());
 let id=j.scene.textures.len();j.scene.textures.push(Texture{name,width:w as _,height:h as _,rgba:dst});j.texture_bytes+=len;id as _
}
#[no_mangle]
unsafe extern "C" fn br_material(ctx:*mut Job,n:*const c_char,c:*const f32,t:c_int)->c_int{
 let j=&mut *ctx;if j.scene.materials.len()>=131072{return -1}let mut color=[1.;4];color.copy_from_slice(slice::from_raw_parts(c,4));for v in &mut color {if !v.is_finite(){*v=1.}*v=v.clamp(0.,1.)}
 let id=j.scene.materials.len();j.scene.materials.push(Material{name:string(n),color,texture:if t>=0&&(t as usize)<j.scene.textures.len(){Some(t as usize)}else{None}});id as _
}
#[no_mangle]
unsafe extern "C" fn br_mesh(ctx:*mut Job,n:*const c_char,v:*const Vertex,nv:usize,idx:*const u32,ni:usize,m:c_int)->c_int{
 let j=&mut *ctx;if nv==0||ni==0||ni%3!=0||nv>12*1024*1024||ni>12*1024*1024||j.scene.meshes.len()>131072{return 0}
 let size=nv*std::mem::size_of::<Vertex>()+ni*4;if j.geometry_bytes+size>768<<20{return 0}
 let src=slice::from_raw_parts(v,nv);let ids=slice::from_raw_parts(idx,ni);if ids.iter().any(|&i|i as usize>=nv){return 0}
 let mut vertices=Vec::new();let mut indices=Vec::new();
 if vertices.try_reserve_exact(nv).is_err()||indices.try_reserve_exact(ni).is_err(){return 0}
 for &v in src{let mut v=v;
  if v.position.iter().any(|k|!k.is_finite()||k.abs()>1e12){return 0}
  for k in 0..3{j.scene.bounds[0][k]=j.scene.bounds[0][k].min(v.position[k]);j.scene.bounds[1][k]=j.scene.bounds[1][k].max(v.position[k]);}
  let l=v.normal.iter().map(|x|x*x).sum::<f32>().sqrt();
  if l.is_finite()&&l>1e-10{for k in &mut v.normal{*k/=l}}else{v.normal=[0.,1.,0.]}
  for k in &mut v.uv{if !k.is_finite(){*k=0.;}}
  vertices.push(v)
 }
 indices.extend_from_slice(ids);j.scene.meshes.push(Mesh{name:string(n),vertices,indices,material:if m>=0&&(m as usize)<j.scene.materials.len(){m as usize}else{0}});
 j.geometry_bytes+=size;1
}
pub fn load(path:&Path)->Result<Scene,String>{
 let kind=match path.extension().and_then(|p|p.to_str()).unwrap_or("").to_ascii_lowercase().as_str(){
 "fbx"=>0,"obj"=>1,"glb"|"gltf"=>2,_=>return Err("Supported formats: FBX, GLB, glTF, OBJ".into())};
 let path=path.canonicalize().map_err(|e|e.to_string())?;let bytes=read_bytes(&path,512<<20)?;
 if bytes.is_empty(){return Err("Empty model file".into())}
 let file=CString::new(path.file_name().ok_or("Missing filename")?.to_string_lossy().as_bytes()).map_err(|_|"Invalid filename")?;
 let mut j=Job{root:path.parent().ok_or("No asset folder")?.to_owned(),geometry_bytes:0,texture_bytes:0,scene:Scene{bounds:[[f32::INFINITY;3],[f32::NEG_INFINITY;3]],materials:vec![Material{name:"Default".into(),color:[0.8,0.8,0.8,1.],texture:None}],..Scene::default()}};
 let mut err=[0 as c_char;1024];let ok=unsafe{br_import((&mut j as *mut Job).cast(),file.as_ptr(),bytes.as_ptr(),bytes.len(),kind,err.as_mut_ptr(),err.len())};
 if ok==0 {return Err(unsafe{string(err.as_ptr())})}if j.scene.meshes.is_empty(){return Err("No visible triangle geometry in this file".into())}Ok(j.scene)
}
