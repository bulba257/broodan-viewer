// System WGL / OpenGL. No renderer DLLs shipped. Retained GPU buffers when
// supported; client arrays remain available on a legacy OpenGL 1.1 driver.
use crate::camera::{Cam,V,add,mul,sub,dot,len};
use brudan_import::{Scene,Vertex};
use crate::game::{Game,Status};
use std::{ffi::{c_void,c_char},ptr::null};
const TEX:u32=0x0de1;const LIGHT:u32=0x0b50;const VERT:u32=0x8074;const NORM:u32=0x8075;const UV:u32=0x8078;
const ARRAY:u32=0x8892;const ELEMENT:u32=0x8893;const FLOAT:u32=0x1406;const INDEX:u32=0x1405;const DRAWT:u32=4;const BLEND:u32=0xbe2;const ATEST:u32=0xbc0;
#[repr(C)]struct Pfd{size:u16,ver:u16,flags:u32,pixel:u8,color:u8,r:u8,rs:u8,g:u8,gs:u8,b:u8,bs:u8,alpha:u8,as_:u8,acc:u8,ar:u8,ag:u8,ab:u8,aa:u8,depth:u8,stencil:u8,aux:u8,layer:u8,res:u8,mask:u32,visible:u32,damage:u32}
#[link(name="user32")]extern "system"{fn GetDC(hwnd:isize)->isize;fn ReleaseDC(hwnd:isize,hdc:isize)->i32;}
#[link(name="gdi32")]extern "system"{fn ChoosePixelFormat(dc:isize,p:*const Pfd)->i32;fn SetPixelFormat(dc:isize,i:i32,p:*const Pfd)->i32;fn SwapBuffers(dc:isize)->i32;}
#[link(name="opengl32")]extern "system"{
fn wglCreateContext(dc:isize)->isize;fn wglMakeCurrent(dc:isize,ctx:isize)->i32;fn wglDeleteContext(ctx:isize)->i32;fn wglGetProcAddress(n:*const c_char)->*const c_void;
fn glViewport(x:i32,y:i32,w:i32,h:i32);fn glOrtho(l:f64,r:f64,b:f64,t:f64,n:f64,f:f64);fn glTranslatef(x:f32,y:f32,z:f32);fn glScalef(x:f32,y:f32,z:f32);fn glRotatef(a:f32,x:f32,y:f32,z:f32);fn glMatrixMode(v:u32);fn glLoadIdentity();fn glLoadMatrixf(p:*const f32);fn glFrustum(l:f64,r:f64,b:f64,t:f64,n:f64,f:f64);
fn glEnable(v:u32);fn glDisable(v:u32);fn glDepthFunc(v:u32);fn glDepthMask(v:u8);fn glBlendFunc(a:u32,b:u32);fn glAlphaFunc(t:u32,v:f32);
fn glClearColor(r:f32,g:f32,b:f32,a:f32);fn glClear(m:u32);fn glGetError()->u32;fn glGetIntegerv(enum_:u32,n:*mut i32);fn glReadPixels(x:i32,y:i32,w:i32,h:i32,fmt:u32,ty:u32,p:*mut c_void);
fn glLightfv(light:u32,pname:u32,value:*const f32);fn glLightModelfv(pname:u32,value:*const f32);fn glLightModeli(p:u32,v:i32);fn glColorMaterial(face:u32,mode:u32);
fn glPolygonOffset(factor:f32,units:f32);fn glTexCoord2f(s:f32,t:f32);fn glBegin(mode:u32);fn glEnd();fn glVertex3f(x:f32,y:f32,z:f32);fn glColor4f(r:f32,g:f32,b:f32,a:f32);
fn glGenTextures(n:i32,p:*mut u32);fn glDeleteTextures(n:i32,p:*const u32);fn glBindTexture(t:u32,n:u32);fn glTexParameteri(t:u32,p:u32,n:i32);fn glPixelStorei(t:u32,p:i32);fn glTexImage2D(t:u32,l:i32,fmt:i32,w:i32,h:i32,b:i32,src:u32,ty:u32,p:*const c_void);
fn glVertexPointer(n:i32,ty:u32,stride:i32,p:*const c_void);fn glNormalPointer(ty:u32,stride:i32,p:*const c_void);fn glTexCoordPointer(n:i32,ty:u32,stride:i32,p:*const c_void);fn glEnableClientState(v:u32);fn glDisableClientState(v:u32);fn glDrawElements(t:u32,n:i32,ty:u32,idx:*const c_void);
}
type Gen=unsafe extern "system" fn(i32,*mut u32);type Del=unsafe extern "system" fn(i32,*const u32);type Bind=unsafe extern "system" fn(u32,u32);type BufferData=unsafe extern "system" fn(u32,isize,*const c_void,u32);type GenMip=unsafe extern "system" fn(u32);
struct Ext{gen:Gen,del:Del,bind:Bind,data:BufferData}
unsafe fn proc(n:&[u8])->Option<*const c_void>{let p=wglGetProcAddress(n.as_ptr().cast());((p as usize)>3&&(p as usize)!=usize::MAX).then_some(p)}
impl Ext{unsafe fn open()->Option<Self>{Some(Self{gen:std::mem::transmute(proc(b"glGenBuffers\0")?),del:std::mem::transmute(proc(b"glDeleteBuffers\0")?),bind:std::mem::transmute(proc(b"glBindBuffer\0")?),data:std::mem::transmute(proc(b"glBufferData\0")?)})}}
#[derive(Default)]struct Part{buf:[u32;2],center:V,transparent:bool}
pub struct Gpu{hwnd:isize,dc:isize,ctx:isize,ext:Option<Ext>,mip:Option<GenMip>,parts:Vec<Part>,tex:Vec<u32>,sort:Vec<(usize,f32)>,maxt:i32,drop_tex:u32,stamp_tex:u32}
// Droplets and temporary surface stamps are render-only. Imported models and
// their texture data are never edited or exported with the effect.
pub struct Fx{pub p:V,pub v:V,pub life:f32,pub size:f32,pub gravity:f32,pub impact:Option<(f32,Stamp)>}
pub struct Stamp{pub center:V,pub radius:f32,pub vertices:Vec<(V,[f32;2])>}
pub struct Aim {
 eye:V,right:V,up:V,fwd:V,near:f64,far:f64,step:f32,
 x:i32,y:i32,w:i32,h:i32,data:Vec<f32>,
}
impl Aim {
 fn point(&self,x:f32,y:f32)->Option<V>{
  let (i,j)=(x.round()as i32+self.w/2,y.round()as i32+self.h/2);
  if i<0||i>=self.w||j<0||j>=self.h{return None}
  let z=self.data[(j*self.w+i)as usize]as f64;
  if !(0.0..0.99999999).contains(&z){return None}
  let d=(2.*self.near*self.far)/(self.far+self.near-(2.*z-1.)*(self.far-self.near));
  let ray=add(self.fwd,add(mul(self.right,(i as f32+self.x as f32)*self.step),mul(self.up,(j as f32+self.y as f32)*self.step)));
  // Tiny eye-facing offset prevents fighting at the same depth.
  Some(add(self.eye,mul(ray,d as f32*(1.-0.00012))))
 }
 pub fn target(&self,x:f32,y:f32,r:f32,angle:f32)->Option<(V,Stamp)>{
  let p=self.point(x,y)?;let d=len(sub(p,self.eye));let mut pts=[None;49];let mut vtx=Vec::with_capacity(216);
  let (si,co)=angle.sin_cos();
  for j in 0..7 {for i in 0..7 {
   let u=i as f32/6.;let v=j as f32/6.;let a=(u*2.-1.)*r;let b=(v*2.-1.)*r;
   let q=self.point(x+a*co-b*si,y+a*si+b*co);
   // A sharp discontinuity means this texel isn't on the visible local
   // surface. No floating quad is generated over a hole or off a silhouette.
   pts[j*7+i]=q.filter(|q|len(sub(*q,p))<d*0.12);
  }}
  let edge=(r*self.step*d/3.).max(1e-10)*4.;
  for j in 0..6 {for i in 0..6 {
   let a=j*7+i;for tri in [[a,a+1,a+8],[a,a+8,a+7]] {
    if let (Some(a),Some(b),Some(c))=(pts[tri[0]],pts[tri[1]],pts[tri[2]]) {
     if len(sub(a,b))>edge||len(sub(a,c))>edge||len(sub(b,c))>edge{continue}
     for (idx,q) in tri.into_iter().zip([a,b,c]){vtx.push((q,[(idx%7)as f32/6.,(idx/7)as f32/6.]));}
    }
   }
  }}
  Some((p,Stamp{center:p,radius:r*self.step*d*0.76,vertices:vtx}))
 }
 pub fn spread(&self)->f32{self.w.min(self.h)as f32*0.25}
}
unsafe fn make_fx_texture(stamp:bool)->u32 {
 const N:usize=64;let mut pixels=vec![0u8;N*N*4];
 let smooth=|t:f32|{let t=t.clamp(0.,1.);t*t*(3.-2.*t)};
 for j in 0..N {for i in 0..N {
  let x=(2.*i as f32+1.)/N as f32-1.;let y=(2.*j as f32+1.)/N as f32-1.;
  let d=x.hypot(y);
  let radius=if stamp{0.80}else{0.77};
  let alpha=smooth((radius-d)*if stamp{16.0}else{8.5});
  let k=(j*N+i)*4;let c=if stamp{[239,211,61]}else{[241,224,113]};
  pixels[k..k+3].copy_from_slice(&c);pixels[k+3]=(alpha*if stamp{113.}else{205.}) as u8;
 }}
 let mut t=0;glGenTextures(1,&mut t);glBindTexture(TEX,t);
 glTexParameteri(TEX,0x2800,0x2601);glTexParameteri(TEX,0x2801,0x2601);
 glTexImage2D(TEX,0,0x1908,N as i32,N as i32,0,0x1908,0x1401,pixels.as_ptr().cast());glBindTexture(TEX,0);t
}
impl Gpu{
pub unsafe fn new(hwnd:isize)->Result<Self,String>{
 let dc=GetDC(hwnd);if dc==0{return Err("Не вдалося отримати вікно для 3D.".into())}let mut p:Pfd=std::mem::zeroed();p.size=std::mem::size_of::<Pfd>()as u16;p.ver=1;p.flags=0x25;p.color=32;p.depth=24;p.stencil=8;
 let pf=ChoosePixelFormat(dc,&p);if pf==0||SetPixelFormat(dc,pf,&p)==0{ReleaseDC(hwnd,dc);return Err("Недоступний формат 3D-вікна OpenGL.".into())}
 let ctx=wglCreateContext(dc);if ctx==0||wglMakeCurrent(dc,ctx)==0{if ctx!=0{wglDeleteContext(ctx);}ReleaseDC(hwnd,dc);return Err("Не вдалося відкрити OpenGL. Перевір драйвер відеокарти.".into())}
 let ext=Ext::open();let mip=proc(b"glGenerateMipmap\0").or_else(||proc(b"glGenerateMipmapEXT\0")).map(|p|std::mem::transmute(p));let mut maxt=0;glGetIntegerv(0xd33,&mut maxt);
 glEnable(0xb71);glDepthFunc(0x203);glEnable(0x0ba1);glEnable(0xb57);glColorMaterial(0x408,0x1602);glLightModeli(0xb52,1);glLightModelfv(0xb53,[0.52,0.52,0.55,1.].as_ptr());
 glEnable(0x4000);glLightfv(0x4000,0x1201,[0.44,0.43,0.42,1.].as_ptr());glEnable(0x4001);glLightfv(0x4001,0x1201,[0.16,0.18,0.22,1.].as_ptr());glBlendFunc(0x302,0x303);glAlphaFunc(0x204,0.035);
 Ok(Self{hwnd,dc,ctx,ext,mip,parts:vec![],tex:vec![],sort:vec![],maxt:maxt.max(64),drop_tex:make_fx_texture(false),stamp_tex:make_fx_texture(true)})
}
unsafe fn release_scene(&mut self){if let Some(e)=&self.ext{(e.bind)(ARRAY,0);(e.bind)(ELEMENT,0);for p in &self.parts{if p.buf[0]!=0{(e.del)(2,p.buf.as_ptr());}}}self.parts.clear();if !self.tex.is_empty(){glDeleteTextures(self.tex.len()as i32,self.tex.as_ptr());}self.tex.clear();self.sort.clear()}
pub unsafe fn upload(&mut self,s:&Scene){
 self.release_scene();self.tex.resize(s.textures.len(),0);if !self.tex.is_empty(){glGenTextures(self.tex.len()as i32,self.tex.as_mut_ptr());}
 glPixelStorei(0xcf5,1);let mut transparent=Vec::with_capacity(s.textures.len());
 for(i,t)in s.textures.iter().enumerate(){glBindTexture(TEX,self.tex[i]);glTexParameteri(TEX,0x2800,0x2601);glTexParameteri(TEX,0x2802,0x2901);glTexParameteri(TEX,0x2803,0x2901);
 let (mut w,mut h)=(t.width as usize,t.height as usize);let mut tmp=Vec::new();let mut rgba=&t.rgba[..];
 if w>self.maxt as usize||h>self.maxt as usize{let s=(w.max(h) as f64/self.maxt as f64).max(1.);let (nw,nh)=(((w as f64/s).round()as usize).max(1),((h as f64/s).round()as usize).max(1));tmp.reserve(nw*nh*4);for y in 0..nh{for x in 0..nw{let i=4*((y*h/nh)*w+x*w/nw);tmp.extend_from_slice(&rgba[i..i+4]);}}rgba=&tmp;w=nw;h=nh;}
 glTexImage2D(TEX,0,0x1908,w as i32,h as i32,0,0x1908,0x1401,rgba.as_ptr().cast());
 glTexParameteri(TEX,0x2801,0x2601);if let Some(mip)=self.mip{while glGetError()!=0{}mip(TEX);if glGetError()==0{glTexParameteri(TEX,0x2801,0x2703);}}
 transparent.push(rgba.iter().skip(3).step_by(4).any(|&a|a>10&&a<246));}
 glBindTexture(TEX,0);
 for m in &s.meshes{let mut part=Part::default();if let Some(mat)=s.materials.get(m.material){part.transparent=mat.color[3]<0.998||mat.texture.and_then(|i|transparent.get(i).copied()).unwrap_or(false);}
 if !m.vertices.is_empty(){let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];for v in &m.vertices{for j in 0..3{lo[j]=lo[j].min(v.position[j]);hi[j]=hi[j].max(v.position[j]);}}part.center=mul(add(lo,hi),0.5);}
 if let Some(e)=&self.ext{while glGetError()!=0{}(e.gen)(2,part.buf.as_mut_ptr());(e.bind)(ARRAY,part.buf[0]);(e.data)(ARRAY,std::mem::size_of_val(&m.vertices[..])as isize,m.vertices.as_ptr().cast(),0x88e4);(e.bind)(ELEMENT,part.buf[1]);(e.data)(ELEMENT,(m.indices.len()*4)as isize,m.indices.as_ptr().cast(),0x88e4);
 if glGetError()!=0{(e.del)(2,part.buf.as_ptr());part.buf=[0,0];}}self.parts.push(part);}
 if let Some(e)=&self.ext{(e.bind)(ARRAY,0);(e.bind)(ELEMENT,0);}
}
unsafe fn mesh(&self,s:&Scene,i:usize,textures:bool){
 let m=&s.meshes[i];let p=&self.parts[i];let mat=s.materials.get(m.material);let mut c=mat.map(|m|m.color).unwrap_or([0.78,0.78,0.8,1.]);let tex=if textures{mat.and_then(|m|m.texture).and_then(|i|self.tex.get(i)).copied().unwrap_or(0)}else{0};
 if !textures{c=[0.80,0.79,0.77,1.];}if tex!=0{glEnable(TEX);glBindTexture(TEX,tex);}else{glDisable(TEX);}glColor4f(c[0],c[1],c[2],c[3]);
 if let Some(e)=&self.ext{(e.bind)(ARRAY,p.buf[0]);(e.bind)(ELEMENT,p.buf[1]);}
 let base=if p.buf[0]!=0{0}else{m.vertices.as_ptr()as usize};let idx=if p.buf[1]!=0{null()}else{m.indices.as_ptr().cast()};let stride=std::mem::size_of::<Vertex>()as i32;
 glVertexPointer(3,FLOAT,stride,base as _);glNormalPointer(FLOAT,stride,(base+12)as _);glTexCoordPointer(2,FLOAT,stride,(base+24)as _);glDrawElements(DRAWT,m.indices.len()as i32,INDEX,idx);
}
#[allow(clippy::too_many_arguments)]pub unsafe fn draw(&mut self,s:Option<&Scene>,cam:&Cam,w:i32,h:i32,textures:bool,grid:bool,bg:V,fx:&[Fx],stamps:&std::collections::VecDeque<Stamp>,pick:bool)->Option<Aim>{
 let (w,h)=(w.max(1),h.max(1));glViewport(0,0,w,h);glClearColor(bg[0],bg[1],bg[2],1.);glDepthMask(1);glClear(0x4100);
 let(n,f)=cam.clip();let t=n*24f64.to_radians().tan();let r=t*w as f64/h as f64;glMatrixMode(0x1701);glLoadIdentity();glFrustum(-r,r,-t,t,n,f);glMatrixMode(0x1700);glLoadIdentity();
 glLightfv(0x4000,0x1203,[-0.43,0.85,1.0,0.].as_ptr());glLightfv(0x4001,0x1203,[0.64,0.10,-0.4,0.].as_ptr());glLoadMatrixf(cam.view().as_ptr());
 if let Some(s)=s{glEnable(LIGHT);glEnable(ATEST);glEnableClientState(VERT);glEnableClientState(NORM);glEnableClientState(UV);glDisable(BLEND);self.sort.clear();
 for i in 0..self.parts.len(){if textures&&self.parts[i].transparent{let z=dot(sub(self.parts[i].center,cam.eye()),cam.forward());self.sort.push((i,z));}else{self.mesh(s,i,textures);}}
 self.sort.sort_unstable_by(|a,b|b.1.total_cmp(&a.1));if !self.sort.is_empty(){glEnable(BLEND);glDepthMask(0);for &(i,_)in &self.sort{self.mesh(s,i,textures);}glDepthMask(1);}
 if let Some(e)=&self.ext{(e.bind)(ARRAY,0);(e.bind)(ELEMENT,0);}
 glDisableClientState(VERT);glDisableClientState(NORM);glDisableClientState(UV);glDisable(LIGHT);glDisable(ATEST);glDisable(TEX);glDisable(BLEND);}
 let hit=if pick{
  // Only read a bounded rectangle around the aim point, even on 4K screens.
  let k=((h as f32*0.115).round()as i32).clamp(8,96);let cx=w/2;let cy=(h as f32*0.465)as i32;
  let sx=(cx-k).max(0);let sy=(cy-k).max(0);let sw=(cx+k+1).min(w)-sx;let sh=(cy+k+1).min(h)-sy;
  let mut data=vec![1f32;(sw*sh)as usize];
  glReadPixels(sx,sy,sw,sh,0x1902,FLOAT,data.as_mut_ptr().cast());
  Some(Aim{eye:cam.eye(),right:cam.right(),up:cam.up(),fwd:cam.forward(),near:n,far:f,
  step:(2.*24f64.to_radians().tan()/h as f64)as f32,x:sx-w/2,y:sy-h/2,w:sw,h:sh,data})
 }else{None};
 if !stamps.is_empty(){
  glEnable(BLEND);glDepthMask(0);glEnable(TEX);glBindTexture(TEX,self.stamp_tex);
  glEnable(0x8037);glPolygonOffset(-1.,-2.);
  glColor4f(1.,1.,1.,1.);glBegin(4);for stamp in stamps{for (pos,uv) in &stamp.vertices{
    glTexCoord2f(uv[0],uv[1]);glVertex3f(pos[0],pos[1],pos[2]);
  }}glEnd();
  glDisable(0x8037);glBindTexture(TEX,0);glDisable(TEX);glDepthMask(1);glDisable(BLEND);
 }
 if grid{let step=10f32.powf((cam.radius*0.22).max(1e-9).log10().floor());let half=24.;let y=cam.lower-0.002*cam.radius;let x=(cam.center[0]/step).round()*step;let z=(cam.center[2]/step).round()*step;
 let light=bg[0]+bg[1]+bg[2]>1.65;glEnable(BLEND);glDepthMask(0);glBegin(1);for i in -24i32..=24{let a=if i%5==0{0.52}else{0.24};let c=if light{[0.40,0.39,0.38]}else{[0.50,0.49,0.47]};glColor4f(c[0],c[1],c[2],a);let d=i as f32*step;glVertex3f(x+d,y,z-half*step);glVertex3f(x+d,y,z+half*step);glVertex3f(x-half*step,y,z+d);glVertex3f(x+half*step,y,z+d);}glEnd();glDepthMask(1);glDisable(BLEND);}
 if !fx.is_empty(){
  glEnable(BLEND);glDepthMask(0);glEnable(TEX);glBindTexture(TEX,self.drop_tex);
  let (right,up)=(cam.right(),cam.up());
  glBegin(7);
  for p in fx{
   let side=mul(right,p.size);let along=mul(up,p.size);glColor4f(1.,1.,1.,(p.life/0.08).clamp(0.,1.));
   for &(x,y) in &[(-1.,-1.),(1.,-1.),(1.,1.),(-1.,1.)] {
    glTexCoord2f((x+1.)*0.5,(y+1.)*0.5);let q=add(p.p,add(mul(side,x),mul(along,y)));glVertex3f(q[0],q[1],q[2]);
   }
  }
  glEnd();glBindTexture(TEX,0);glDisable(TEX);glDepthMask(1);glDisable(BLEND);
 }
 SwapBuffers(self.dc);hit
}
// Original mini-game: one orthographic scene, native system GL, same loaded
// geometry/material buffers. The real model is transformed only while drawing.
pub unsafe fn draw_game(&mut self,s:&Scene,g:&Game,w:i32,h:i32,textures:bool,palette:[V;4],corner_px:f32){
 let(w,h)=(w.max(1),h.max(1));let a=g.aspect.max(0.1);
 // Fill the actual existing content frame with the surrounding UI color.
 // The play area is one cutout (the complement of the wall union), not an
 // independent framed box. Smooth its single boundary at ALL four edges.
 let [base,wall,edge,ink]=palette;
 glViewport(0,0,w,h);glClearColor(wall[0],wall[1],wall[2],1.);glDepthMask(1);glClear(0x4100);
 glMatrixMode(0x1701);glLoadIdentity();glOrtho(-a as f64,a as f64,-1.,1.,-5.,5.);glMatrixMode(0x1700);glLoadIdentity();
 glDisable(LIGHT);glDisable(TEX);glDisable(BLEND);glDisable(ATEST);glDisable(0xb71);
 let contour=crate::game_shape::contour(g,w,h,corner_px);
 let triangles=crate::game_shape::triangles(&contour);
 if !triangles.is_empty(){
  col(base);glBegin(4);for tri in triangles{for k in tri{let p=contour[k];glVertex3f(p[0],p[1],0.);}}glEnd();
  // The only outline is the actual boundary of the cutout. It never
  // crosses a wall base or draws a divider between same-color surfaces.
  // Use a genuine filled inward ribbon: WGL implementations can drop
  // the bottom/right diamond-exit pixels of GL_LINE_LOOP and region clips.
  // The complete stroke instead lies safely INSIDE all four edges.
  let inner=crate::game_shape::stroke_inner(&contour,a,w,h,1.15);
  glDisable(BLEND);col(edge);glBegin(4);
  if inner.len()==contour.len(){for i in 0..contour.len(){let j=(i+1)%contour.len();
   for p in [contour[i],inner[i],inner[j],contour[i],inner[j],contour[j]]{glVertex3f(p[0],p[1],0.);}
  }}glEnd();
 }
 // The playable avatar is the exact currently loaded geometry, pivoted around
 // its bounds, scaled to the physical hit circle and tilted with motion.
 glEnable(0xb71);glEnable(LIGHT);glEnable(ATEST);glDisable(BLEND);glEnableClientState(VERT);glEnableClientState(NORM);glEnableClientState(UV);
 glLightfv(0x4000,0x1203,[-0.43,0.85,1.0,0.].as_ptr());glLightfv(0x4001,0x1203,[0.64,0.10,-0.4,0.].as_ptr());
 let center=mul(add(s.bounds[0],s.bounds[1]),0.5);
 let radius=(len(sub(s.bounds[1],s.bounds[0]))*0.5).max(1e-12);
 let scale=(g.player_radius()/radius).min(1e11);
 glTranslatef(g.player_x(),g.y,0.3);glRotatef((g.velocity*15.).clamp(-40.,24.),0.,0.,1.);glRotatef(26.,0.,1.,0.);glRotatef(9.,1.,0.,0.);glScalef(scale,scale,scale);glTranslatef(-center[0],-center[1],-center[2]);
 self.sort.clear();
 for i in 0..self.parts.len(){if textures&&self.parts[i].transparent{
 let p=self.parts[i].center;let d=p[0]*(-26f32.to_radians().sin())+p[2]*26f32.to_radians().cos();self.sort.push((i,-d));
 }else{self.mesh(s,i,textures);}}
 self.sort.sort_unstable_by(|u,v|v.1.total_cmp(&u.1));if !self.sort.is_empty(){glEnable(BLEND);glDepthMask(0);for &(i,_)in &self.sort{self.mesh(s,i,textures);}glDepthMask(1);}
 if let Some(e)=&self.ext{(e.bind)(ARRAY,0);(e.bind)(ELEMENT,0);}
 glDisableClientState(VERT);glDisableClientState(NORM);glDisableClientState(UV);glDisable(LIGHT);glDisable(ATEST);glDisable(TEX);glDisable(BLEND);glLoadIdentity();
 glDisable(0xb71);
 // Same compact header hierarchy, but text floats ON the field instead
 // of making a solid band or drawing a divider through the walls.
 let best=g.best.max(g.score);
 let margin=(34./h as f32).min(a*0.1);let left=-a+margin;let right=a-margin;
 let status=match g.status{
  Status::Ready=>format!("ПРОБІЛ / ЛКМ - СТАРТ   РЕКОРД {}",best),
  Status::Playing=>format!("РАХУНОК {}   РЕКОРД {}",g.score,best),
  Status::Dead=>format!("ГРУ ЗАВЕРШЕНО {}   РЕКОРД {}",g.score,best)
 };
 let back="B / ESC - НАЗАД";let ss=0.0058f32.min((right-left)/(6.*(status.chars().count()+back.chars().count()+5)as f32));
 game_text_left(&status,left,0.963,ss,ink);
 game_text_left(back,right-back.chars().count()as f32*6.*ss,0.963,ss,ink);
 game_text_left("BROODAN FLIGHT",left,0.900,0.0084f32.min(a/60.),ink);
 if matches!(g.status,Status::Playing){
  game_text_left("ПРОБІЛ / ЛКМ - СТРИБОК",left,0.817,0.0054f32.min(a/90.),ink);
 }else if matches!(g.status,Status::Dead){
  game_text_left("ПРОБІЛ / ЛКМ - ЩЕ РАЗ",left,0.817,0.0054f32.min(a/90.),ink);
 }
 game_text(&g.score.to_string(),0.,0.79,0.014,ink);
 glEnable(0xb71);glDepthMask(1);SwapBuffers(self.dc);
}
}
unsafe fn col(c:V){glColor4f(c[0],c[1],c[2],1.)}
unsafe fn rect(l:f32,b:f32,r:f32,t:f32,c:V){if r<=l||t<=b{return}col(c);glBegin(7);glVertex3f(l,b,0.);glVertex3f(r,b,0.);glVertex3f(r,t,0.);glVertex3f(l,t,0.);glEnd();}
fn glyph(ch:char)->[u8;7]{match ch{
 '0'=>[14,17,19,21,25,17,14],'1'=>[4,12,4,4,4,4,14],'2'=>[14,17,1,2,4,8,31],'3'=>[30,1,1,14,1,1,30],'4'=>[2,6,10,18,31,2,2],
 '5'=>[31,16,16,30,1,1,30],'6'=>[14,16,16,30,17,17,14],'7'=>[31,1,2,4,8,8,8],'8'=>[14,17,17,14,17,17,14],'9'=>[14,17,17,15,1,1,14],
 'A'|'А'=>[14,17,17,31,17,17,17],'B'|'В'=>[30,17,17,30,17,17,30],'C'|'С'=>[14,17,16,16,16,17,14],'D'=>[30,17,17,17,17,17,30],
 'E'|'Е'=>[31,16,16,30,16,16,31],'F'=>[31,16,16,30,16,16,16],'G'=>[14,17,16,23,17,17,14],'H'|'Н'=>[17,17,17,31,17,17,17],
 'I'|'І'=>[14,4,4,4,4,4,14],'K'|'К'=>[17,18,20,24,20,18,17],'L'=>[16,16,16,16,16,16,31],'M'|'М'=>[17,27,21,21,17,17,17],
 'N'=>[17,25,21,19,17,17,17],'O'|'О'=>[14,17,17,17,17,17,14],'P'|'Р'=>[30,17,17,30,16,16,16],'R'=>[30,17,17,30,20,18,17],
 'S'=>[15,16,16,14,1,1,30],'T'|'Т'=>[31,4,4,4,4,4,4],'U'=>[17,17,17,17,17,17,14],'X'|'Х'=>[17,17,10,4,10,17,17],
 'Б'=>[31,16,16,30,17,17,30],'Г'=>[31,16,16,16,16,16,16],'Д'=>[14,10,10,10,18,31,17],'З'=>[30,1,1,14,1,1,30],
 'И'=>[17,17,19,21,25,17,17],'Л'=>[7,9,9,9,9,17,17],'П'=>[31,17,17,17,17,17,17],'У'=>[17,17,10,4,4,8,16],
 'Ч'=>[17,17,17,15,1,1,1],'Ш'=>[21,21,21,21,21,21,31],'Щ'=>[21,21,21,21,21,31,1],'Ь'=>[16,16,16,30,17,17,30],
 'Я'=>[15,17,17,15,5,9,17],'/' =>[1,2,2,4,8,8,16],'-' =>[0,0,0,31,0,0,0],_=>[0;7]
}}
unsafe fn game_text(label:&str,cx:f32,y:f32,s:f32,c:V){
 let width=label.chars().count()as f32*s*6.;game_text_left(label,cx-width*0.5,y,s,c);
}
unsafe fn game_text_left(label:&str,left:f32,y:f32,s:f32,c:V){
 for(i,ch)in label.chars().enumerate(){let rows=glyph(ch);let x=left+i as f32*s*6.;
  for(r,row)in rows.iter().enumerate(){for k in 0..5{if row&(1<<(4-k))!=0{let l=x+k as f32*s;let t=y-r as f32*s;rect(l,t-s,l+s,t,c);}}}
 }
}
impl Drop for Gpu{fn drop(&mut self){unsafe{wglMakeCurrent(self.dc,self.ctx);self.release_scene();glDeleteTextures(1,&self.drop_tex);glDeleteTextures(1,&self.stamp_tex);wglMakeCurrent(0,0);wglDeleteContext(self.ctx);ReleaseDC(self.hwnd,self.dc);}}}
