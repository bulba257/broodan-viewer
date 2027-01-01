//! Static mesh export. Only flattened geometry, normals, first UV set and
//! base-colour materials/textures survive the importer. No rig/clip export.
use std::{fs::{self,OpenOptions,File},path::{Path,PathBuf},sync::atomic::{AtomicU64,Ordering},io::{self,Write,BufWriter}};
use brudan_import::{Scene,Texture};
use serde_json::{json,Value};
use base64::Engine;
static SEQ:AtomicU64=AtomicU64::new(0);
fn seq()->u64{SEQ.fetch_add(1,Ordering::Relaxed)}
fn parent(p:&Path)->&Path {p.parent().filter(|s|!s.as_os_str().is_empty()).unwrap_or(Path::new("."))}
fn normalized(v:[f32;3])->[f32;3]{
 let mag=(v[0] as f64).hypot(v[1] as f64).hypot(v[2] as f64);
 if mag < 1.0e-12_f64 {[0.,1.,0.]} else {v.map(|x|(x as f64/mag) as f32)}
}
fn validate(s:&Scene)->Result<(),String>{
 if s.meshes.is_empty(){return Err("Немає геометрії для експорту.".into())}
 let mut bytes:u64=0;
 for m in &s.meshes {
  if m.vertices.is_empty()||m.indices.is_empty()||m.indices.len()%3!=0||m.material>=s.materials.len()||m.indices.iter().any(|&i| i as usize>=m.vertices.len()){return Err(format!("Некоректна геометрія: {}",m.name))}
  if m.vertices.iter().any(|v| !v.position.iter().chain(&v.normal).chain(&v.uv).all(|x|x.is_finite())) {return Err(format!("Некоректні координати: {}",m.name))}
  bytes=bytes.saturating_add(32*m.vertices.len() as u64+4*m.indices.len() as u64);
 }
 for m in &s.materials {if m.color.iter().any(|x|!x.is_finite())||m.texture.map_or(false,|i| i>=s.textures.len()){return Err(format!("Некоректний матеріал: {}",m.name))}}
 for t in &s.textures {
  if t.width==0||t.height==0||((t.width as usize).checked_mul(t.height as usize).and_then(|n|n.checked_mul(4)))!=Some(t.rgba.len()){return Err(format!("Некоректна текстура: {}",t.name))}
  bytes=bytes.saturating_add(t.rgba.len() as u64);
 }
 if bytes>768*1024*1024 {return Err("Сцена завелика для цього експортера (768 МіБ).".into())} Ok(())
}
// Temps and sidecar dirs are always ours, created with exclusive OS semantics.
// Windows rename replaces an existing file only after the complete output is flushed.
struct Tmp(PathBuf);
impl Drop for Tmp {fn drop(&mut self){let _=fs::remove_file(&self.0);}}
fn atomic(path:&Path, f:impl FnOnce(&mut BufWriter<File>)->Result<(),String>)->Result<(),String>{
 let (tmp,mut writer)=loop{let x=parent(path).join(format!(".brudan-{}-{}.tmp",std::process::id(),seq()));
  match OpenOptions::new().write(true).create_new(true).open(&x){Ok(v)=>break (Tmp(x),BufWriter::new(v)),Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e.to_string())}};
 f(&mut writer)?;writer.flush().map_err(|e|e.to_string())?;writer.get_ref().sync_all().map_err(|e|e.to_string())?;drop(writer);
 fs::rename(&tmp.0,path).map_err(|e|format!("Не вдалося зберегти {}: {e}",path.display()))
}
fn png(t:&Texture)->Result<Vec<u8>,String>{
 let mut data=Vec::new(); {let mut e=png::Encoder::new(&mut data,t.width,t.height);e.set_color(png::ColorType::Rgba);e.set_depth(png::BitDepth::Eight);e.set_compression(png::Compression::Fast);let mut w=e.write_header().map_err(|e|e.to_string())?;w.write_image_data(&t.rgba).map_err(|e|e.to_string())?;w.finish().map_err(|e|e.to_string())?;}Ok(data)
}
fn view(v:&mut Vec<Value>,off:usize,len:usize,target:Option<u32>,stride:Option<u32>)->usize{
 let i=v.len();let mut a=json!({"buffer":0,"byteOffset":off,"byteLength":len}); if let Some(t)=target{a["target"]=json!(t)} if let Some(st)=stride{a["byteStride"]=json!(st)}v.push(a);i
}
fn pad(b:&mut Vec<u8>,x:u8){while b.len()%4!=0{b.push(x)}}
fn gltf(path:&Path,s:&Scene,binary:bool)->Result<(),String>{
 let mut buf=Vec::new();let mut views=vec![];let mut accessors=vec![];let mut meshes=vec![];let mut nodes=vec![];
 for (mi,m) in s.meshes.iter().enumerate(){
  let offset=buf.len();let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];
  for v in &m.vertices{for i in 0..3{lo[i]=lo[i].min(v.position[i]);hi[i]=hi[i].max(v.position[i]);}
   for f in v.position.into_iter().chain(normalized(v.normal)).chain(v.uv){buf.extend_from_slice(&f.to_le_bytes());}}
  let v=view(&mut views,offset,buf.len()-offset,Some(34962),Some(32));let ix=accessors.len();let count=m.vertices.len();
  accessors.push(json!({"bufferView":v,"byteOffset":0,"componentType":5126,"count":count,"type":"VEC3","min":lo,"max":hi}));
  accessors.push(json!({"bufferView":v,"byteOffset":12,"componentType":5126,"count":count,"type":"VEC3"}));
  accessors.push(json!({"bufferView":v,"byteOffset":24,"componentType":5126,"count":count,"type":"VEC2"}));
  let start=buf.len();for i in &m.indices{buf.extend_from_slice(&i.to_le_bytes())}let iv=view(&mut views,start,buf.len()-start,Some(34963),None);
  accessors.push(json!({"bufferView":iv,"byteOffset":0,"componentType":5125,"count":m.indices.len(),"type":"SCALAR"}));
  meshes.push(json!({"name":m.name,"primitives":[{"attributes":{"POSITION":ix,"NORMAL":ix+1,"TEXCOORD_0":ix+2},"indices":ix+3,"material":m.material}]}));
  nodes.push(json!({"mesh":mi,"name":m.name}));
 }
 let mut images=vec![];let mut textures=vec![];let mut trans=vec![];
 for (idx,t) in s.textures.iter().enumerate(){let p=png(t)?;pad(&mut buf,0);let off=buf.len();buf.extend_from_slice(&p);let bv=view(&mut views,off,p.len(),None,None);images.push(json!({"name":t.name,"mimeType":"image/png","bufferView":bv}));textures.push(json!({"source":idx}));trans.push(t.rgba.chunks_exact(4).any(|x|x[3]<255));}
 let mats=s.materials.iter().map(|m|{let mut p=json!({"baseColorFactor":m.color.map(|x|x.clamp(0.,1.)),"roughnessFactor":1.0,"metallicFactor":0.0});
  if let Some(i)=m.texture{p["baseColorTexture"]=json!({"index":i});}
  let mut v=json!({"name":m.name,"doubleSided":true,"pbrMetallicRoughness":p}); if m.color[3]<0.99999||m.texture.map_or(false,|i|trans[i]){v["alphaMode"]=json!("BLEND");}v}).collect::<Vec<_>>();
 let mut data=json!({"asset":{"version":"2.0","generator":"Broodan 3D Viewer"},"scene":0,"scenes":[{"nodes":(0..s.meshes.len()).collect::<Vec<_>>()}],"nodes":nodes,"meshes":meshes,"accessors":accessors,"bufferViews":views,"buffers":[{"byteLength":buf.len()}],"materials":mats});
 if !images.is_empty(){data["images"]=Value::Array(images);data["textures"]=Value::Array(textures);}
 if !binary{let mut uri=String::from("data:application/octet-stream;base64,");base64::engine::general_purpose::STANDARD.encode_string(&buf,&mut uri);data["buffers"][0]["uri"]=Value::String(uri);drop(buf);return atomic(path,|w|serde_json::to_writer(w,&data).map_err(|e|e.to_string()));}
 let mut j=serde_json::to_vec(&data).map_err(|e|e.to_string())?;pad(&mut j,0x20);pad(&mut buf,0);
 let total=u32::try_from(28usize+j.len()+buf.len()).map_err(|_|"Формат GLB обмежений 4 ГіБ.")?;
 atomic(path,|w|{w.write_all(b"glTF").and_then(|_|w.write_all(&2u32.to_le_bytes())).and_then(|_|w.write_all(&total.to_le_bytes())).map_err(|e|e.to_string())?;
  for (v,id) in [(&j,b"JSON"),(&buf,b"BIN\0")]{w.write_all(&(v.len() as u32).to_le_bytes()).and_then(|_|w.write_all(id)).and_then(|_|w.write_all(v)).map_err(|e|e.to_string())?;}Ok(())})
}
fn token(s:&str)->String{s.chars().map(|c|if c.is_alphanumeric()||c=='-'||c=='_'{c}else{'_'}).take(100).collect()}
fn obj(path:&Path,s:&Scene)->Result<(),String>{
 // Resource directory names are ASCII and independent of source names. This prevents
 // both path traversal and overwriting unrelated .mtl or PNG files of the same name.
 let (folder,name)=loop{let n=format!("BroodanAssets_{}_{}",std::process::id(),seq());let p=parent(path).join(&n);match fs::create_dir(&p){Ok(())=>break(p,n),Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e.to_string())}};
 let mtl_path=parent(path).join(format!("{name}.mtl"));
 let mtl_file=match OpenOptions::new().write(true).create_new(true).open(&mtl_path){Ok(f)=>f,Err(e)=>{let _=fs::remove_dir(&folder);return Err(e.to_string());}};
 let run=|| -> Result<(),String>{for (i,t) in s.textures.iter().enumerate(){fs::write(folder.join(format!("tex_{i}.png")),png(t)?).map_err(|e|e.to_string())?;}
  let mut mtl=BufWriter::new(mtl_file);
  for (i,m) in s.materials.iter().enumerate(){writeln!(mtl,"newmtl mat_{i}_{}\nKd {} {} {}\nd {}\nillum 2",token(&m.name),m.color[0],m.color[1],m.color[2],m.color[3]).map_err(|e|e.to_string())?;if let Some(t)=m.texture{writeln!(mtl,"map_Kd {name}/tex_{t}.png").map_err(|e|e.to_string())?;}writeln!(mtl).map_err(|e|e.to_string())?;}mtl.flush().map_err(|e|e.to_string())?;
  atomic(path,|w|{let writeobj=||->io::Result<()> {writeln!(w,"# Broodan Viewer - keep sibling {name} folder\nmtllib {name}.mtl")?;let mut base=1usize;
   for (i,m) in s.meshes.iter().enumerate(){writeln!(w,"o mesh_{i}_{}\nusemtl mat_{}_{}",token(&m.name),m.material,token(&s.materials[m.material].name))?;
    for v in &m.vertices{writeln!(w,"v {} {} {}",v.position[0],v.position[1],v.position[2])?}for v in &m.vertices{writeln!(w,"vt {} {}",v.uv[0],1.0-v.uv[1])?}for v in &m.vertices{let n=normalized(v.normal);writeln!(w,"vn {} {} {}",n[0],n[1],n[2])?}
    for tri in m.indices.chunks_exact(3){let a=base+tri[0] as usize;let b=base+tri[1] as usize;let c=base+tri[2] as usize;writeln!(w,"f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}")?}base+=m.vertices.len();}Ok(())};let mut writeobj=writeobj;writeobj().map_err(|e|e.to_string())})
 };
 let out=run();if out.is_err(){// Remove only files created by us, never unrelated entries.
 for i in 0..s.textures.len(){let _=fs::remove_file(folder.join(format!("tex_{i}.png")));}let _=fs::remove_file(&mtl_path);let _=fs::remove_dir(folder);}
 out
}
/// Caller must obtain explicit overwrite approval before passing an existing path.
pub fn export_scene(path:&Path,scene:&Scene)->Result<(),String>{validate(scene)?;match path.extension().and_then(|s|s.to_str()).map(str::to_ascii_lowercase).as_deref(){Some("glb")=>gltf(path,scene,true),Some("gltf")=>gltf(path,scene,false),Some("obj")=>obj(path,scene),_=>Err("Для експорту вибери GLB, glTF або OBJ. FBX доступний для відкриття.".into())}}
