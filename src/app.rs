use crate::camera::{Cam,V,add,mul,sub,dot,len};
use crate::gl::{Gpu,Fx,Aim,Stamp};
use crate::game::{Game,Status};
use std::collections::VecDeque;
use brudan_import::Scene;
use std::{path::{Path,PathBuf},sync::{Arc,mpsc::{self,Receiver,TryRecvError}},time::Instant};
enum Work{Opened(PathBuf,Result<Scene,String>),Saved(PathBuf,Result<(),String>)}
pub struct App{gpu:Gpu,cam:Cam,scene:Option<Arc<Scene>>,source:Option<PathBuf>,rx:Option<Receiver<Work>>,next:Option<PathBuf>,
 w:i32,h:i32,dirty:bool,status:String,stats:String,title:String,bg:V,textures:bool,grid:bool,fly:bool,spraying:bool,fx:Vec<Fx>,aim:Option<Aim>,stamps:VecDeque<Stamp>,spray_time:f32,rng:u32,last:Instant,since_pixel:f32,emitter:f32,game:Option<Game>,game_best:u32,game_palette:[V;4],game_corner_px:f32}
impl App{
 pub unsafe fn new(hwnd:isize)->Result<Self,String>{Ok(Self{gpu:Gpu::new(hwnd)?,cam:Cam::new(),scene:None,source:None,rx:None,next:None,w:1,h:1,dirty:true,status:"Готово".into(),stats:String::new(),title:String::new(),bg:[0.112,0.106,0.103],textures:true,grid:true,fly:false,spraying:false,fx:Vec::with_capacity(128),aim:None,stamps:VecDeque::with_capacity(256),spray_time:0.,rng:1173345,last:Instant::now(),since_pixel:1.,emitter:0.,game:None,game_best:0,game_palette:[[24./255.,24./255.,23./255.],[29./255.,28./255.,27./255.],[53./255.,51./255.,49./255.],[168./255.,167./255.,164./255.]],game_corner_px:9.})}
 pub fn title(&self)->&str{&self.title}pub fn status(&self)->&str{&self.status}pub fn stats(&self)->&str{&self.stats}pub fn loaded(&self)->bool{self.scene.is_some()} pub fn loading(&self)->bool{self.rx.is_some()}
 pub fn resize(&mut self,w:i32,h:i32){self.w=w.max(1);self.h=h.max(1);self.cam.aspect=self.w as f32/self.h as f32;if let Some(g)=self.game.as_mut(){g.resize(self.cam.aspect);}self.dirty=true;}
 pub fn open(&mut self,p:PathBuf){self.quit_game();if self.rx.is_some(){self.status=format!("У черзі: {}",name(&p));self.next=Some(p);return}
 self.status=format!("Відкриваємо {}…",name(&p));let(tx,rx)=mpsc::channel();let res=std::thread::Builder::new().name("brudan-import".into()).spawn(move||{let s=brudan_import::load(&p);let _=tx.send(Work::Opened(p,s));});match res{Ok(_)=>self.rx=Some(rx),Err(e)=>self.status=format!("Не вдалося почати імпорт: {e}")};}
 pub fn export(&mut self,p:PathBuf){if self.rx.is_some(){return} let Some(s)=self.scene.clone()else{return};
 if let Some(source)=&self.source{if p.canonicalize().ok().zip(source.canonicalize().ok()).is_some_and(|(a,b)|a==b||a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())){self.status="Оригінал захищено: вибери інше ім’я або іншу папку.".into();return}}
 self.status=format!("Зберігаємо {}…",name(&p));let(tx,rx)=mpsc::channel();let res=std::thread::Builder::new().name("brudan-export".into()).spawn(move||{let s=brudan_export::export_scene(&p,&s);let _=tx.send(Work::Saved(p,s));});match res{Ok(_)=>self.rx=Some(rx),Err(e)=>self.status=format!("Не вдалося почати експорт: {e}")};}
 pub fn orbit(&mut self,x:f32,y:f32){if self.game_active(){return}self.cam.orbit(x,y);self.touch();}pub fn look(&mut self,x:f32,y:f32){if self.game_active(){return}self.cam.look(x,y);self.touch();}
 pub fn fly(&mut self,z:f32,x:f32,y:f32,fast:bool,dt:f32){if self.game_active(){return}self.cam.fly(z,x,y,fast,dt);self.touch();}
 pub fn pan(&mut self,x:f32,y:f32){if self.game_active(){return}self.cam.pan(x,y,self.h as f32);self.touch();}
 pub fn zoom(&mut self,n:f32){if self.game_active(){return}if self.fly{self.cam.fly(n,0.,0.,false,0.085*n.abs().min(3.));}else{self.cam.zoom(n);}self.touch();}
 pub fn reset(&mut self){if self.game_active(){return}self.cam.reset();self.clear_fx();self.touch();}
 pub fn set_fly(&mut self,on:bool){if self.game_active(){return}if self.fly&&!on{let e=self.cam.eye();let v=self.cam.forward();let d=dot(sub(self.cam.center,e),v);if d>self.cam.radius*0.01{self.cam.dist=d.min(self.cam.radius*400.);self.cam.target=add(e,mul(v,self.cam.dist));}}self.fly=on;self.touch();}
 pub fn set_textures(&mut self,on:bool){self.textures=on;self.dirty=true;}
 pub fn set_grid(&mut self,on:bool){self.grid=on;self.dirty=true;}pub fn set_background(&mut self,c:V){self.bg=c;self.dirty=true;}
 pub fn set_game_palette(&mut self,palette:[V;4]){self.game_palette=palette;self.dirty=true;}
 pub fn set_game_corner_px(&mut self,r:f32){self.game_corner_px=r.max(0.5);self.dirty=true;}
 pub fn spray(&mut self,on:bool){if on&&self.game_active(){return}if self.spraying!=on{self.spraying=on;if on&&self.scene.is_some(){self.emitter=1.;self.since_pixel=1.;self.spray_time=0.;self.aim=None;}self.dirty=true;}}
 pub fn clear_fx(&mut self){self.fx.clear();self.stamps.clear();self.aim=None;self.spray_time=0.;self.dirty=true;}
 fn touch(&mut self){self.dirty=true;self.since_pixel=0.16;}
 pub fn game_active(&self)->bool{self.game.is_some()}
 pub fn toggle_game(&mut self)->bool{
  if self.game_active(){self.quit_game();return false}
  if self.loading(){self.status="Почекай завершення операції…".into();return false}
  if self.scene.is_none(){self.status="Спочатку відкрий 3D-модель, щоб зіграти.".into();return false}
  self.spraying=false;self.fx.clear();self.aim=None;
  let mut g=Game::new();g.resize(self.w as f32/self.h as f32);g.best=self.game_best;
  self.game=Some(g);self.dirty=true;self.last=Instant::now();true
 }
 pub fn quit_game(&mut self){if let Some(g)=self.game.take(){self.game_best=self.game_best.max(g.best).max(g.score);self.dirty=true;self.last=Instant::now();}}
 pub fn game_flap(&mut self){if let Some(g)=self.game.as_mut(){g.flap();self.dirty=true;}}
 pub fn game_status(&self)->String{match self.game.as_ref(){Some(g)=>match g.status{
  Status::Ready=>"Пробіл / ЛКМ — старт   •   B / Esc — назад".into(),
  Status::Playing=>format!("Рахунок: {}   •   Рекорд: {}   •   Пробіл / ЛКМ — стрибок",g.score,g.best.max(g.score)),
  Status::Dead=>format!("Гру завершено: {}   •   Рекорд: {}   •   Пробіл / ЛКМ — ще раз",g.score,g.best.max(g.score))},None=>String::new()}}
 pub fn needs_paint(&mut self){self.dirty=true;}pub fn render(&mut self){
 if let (Some(s),Some(g))=(self.scene.as_ref(),self.game.as_ref()){unsafe{self.gpu.draw_game(s,g,self.w,self.h,self.textures,self.game_palette,self.game_corner_px);}self.dirty=false;return}
 let pick=self.spraying&&self.since_pixel>=0.12;if pick{self.since_pixel=0.;}let h=unsafe{self.gpu.draw(self.scene.as_deref(),&self.cam,self.w,self.h,self.textures,self.grid,self.bg,&self.fx,&self.stamps,pick)};if pick{self.aim=h;}self.dirty=false;}
 pub fn tick(&mut self)->bool{
 let mut altered=false;let r=self.rx.as_ref().map(|r|r.try_recv());match r{
 Some(Ok(job))=>{self.rx=None;altered=true;match job{Work::Opened(p,result)=>match result{Ok(scene)=>{if self.next.is_none(){self.cam.bounds(scene.bounds);self.stats=format!("{} мешів  ·  {} трикутників  ·  {} текстур",scene.meshes.len(),num(scene.meshes.iter().map(|m|m.indices.len()/3).sum()),scene.textures.len());self.title=name(&p);self.status="Модель відкрита".into();self.source=Some(p);self.clear_fx();self.spraying=false;unsafe{self.gpu.upload(&scene);}self.scene=Some(Arc::new(scene));self.touch();}},Err(e)=>{self.status=format!("Не відкрито: {e}");}},Work::Saved(p,result)=>self.status=match result{Ok(())=>format!("Збережено: {}",name(&p)),Err(e)=>format!("Не збережено: {e}")}}
 if let Some(p)=self.next.take(){self.open(p);}},
 Some(Err(TryRecvError::Disconnected))=>{self.rx=None;self.status="Операцію перервано.".into();altered=true;},_=>{}}
 let now=Instant::now();let dt=now.duration_since(self.last).as_secs_f32().clamp(0.,0.06);self.last=now;self.since_pixel+=dt;
 if let Some(g)=self.game.as_mut(){if matches!(g.status,Status::Playing){g.tick(dt);self.dirty=true;}}
 else if self.scene.is_some()&&(self.spraying||!self.fx.is_empty()){self.update_fx(dt);self.dirty=true;}
 if self.dirty&&self.scene.is_some(){self.render();true}else{altered}
 }
 fn rnd(&mut self)->f32{self.rng=self.rng.wrapping_mul(1664525).wrapping_add(1013904223);((self.rng>>8)as f32)*(1./16777216.)}
 fn update_fx(&mut self,dt:f32){
  let f=self.cam.forward();let rt=self.cam.right();let up=self.cam.up();let eye=self.cam.eye();
  if self.spraying {
   self.spray_time+=dt;self.emitter=(self.emitter+dt*54.).min(6.);
   while self.emitter>=1.&&self.fx.len()<112 {
    self.emitter-=1.;
    let spread=self.aim.as_ref().map(Aim::spread).unwrap_or(14.);
    let widen=(0.38+0.62*(self.spray_time/3.).clamp(0.,1.))*spread;
    let x=(self.rnd()-0.5)*1.40*widen;let y=(self.rnd()-0.5)*1.25*widen;
    let r=(0.28+0.17*self.rnd())*spread;let angle=self.rnd()*std::f32::consts::TAU;
    let surface=self.aim.as_ref().and_then(|aim|aim.target(x,y,r,angle));
    let fallback=self.cam.dist.clamp(self.cam.radius*0.01,self.cam.radius*60.);
    let distance=surface.as_ref().map(|(p,_)|dot(sub(*p,eye),f)).unwrap_or(fallback).max(self.cam.radius*0.002);
    let origin=add(eye,add(mul(f,0.21*distance),mul(up,-0.097*distance)));
    let dest=surface.as_ref().map(|(p,_)|*p).unwrap_or_else(||add(eye,add(mul(f,distance),add(mul(rt,x*0.001*distance),mul(up,-0.031*distance)))));
    let flight=0.50+0.027*self.rnd();let g=distance*0.82;
    let mut v=mul(sub(dest,origin),1./flight);v[1]+=g*flight*0.5;
    let size=distance*(0.0019+0.00045*self.rnd());
    self.fx.push(Fx{p:origin,v,life:if surface.is_some(){flight+0.01}else{0.92},size,gravity:g,impact:surface.map(|(_,stamp)|(flight,stamp))});
   }
  }
  for p in &mut self.fx{
   p.life-=dt;p.p=add(p.p,mul(p.v,dt));p.p[1]-=0.5*p.gravity*dt*dt;p.v[1]-=p.gravity*dt;
   // Timing follows the exact ballistic flight to each previously sampled world point.
   if let Some((t,_))=p.impact.as_mut(){*t-=dt;if *t<=0.{
      let (_,stamp)=p.impact.take().unwrap();if !stamp.vertices.is_empty() && !self.stamps.iter().any(|old|len(sub(old.center,stamp.center)) < (old.radius+stamp.radius)*0.62){
       if self.stamps.len()>=256{self.stamps.pop_front();}
       self.stamps.push_back(stamp);
      }p.life=0.;
   }}else if p.p[1]<self.cam.lower-self.cam.radius*0.025{p.life=0.;}
  }
  self.fx.retain(|p|p.life>0.);
 }
}
fn name(p:&Path)->String{p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned()}
fn num(n:usize)->String{let s=n.to_string();let mut t=String::new();for(i,c)in s.chars().enumerate(){if i>0&&(s.len()-i)%3==0{t.push(' ');}t.push(c);}t}
