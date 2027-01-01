// Broodan Hub shell. Offline, native Win32/GDI; one dedicated OpenGL child.
#[path = "uiffi.rs"] mod win;
use win::*;
use crate::app::App;
use std::{ffi::OsString,path::{Path,PathBuf},mem::zeroed,ptr::{null,null_mut},time::{Instant,Duration}};
use std::os::windows::ffi::OsStringExt;
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(std::iter::once(0)).collect()}
fn rc(l:i32,t:i32,r:i32,b:i32)->Rect{Rect{l,t,r,b}}
fn inside(r:Rect,x:i32,y:i32)->bool{x>=r.l&&x<r.r&&y>=r.t&&y<r.b}
fn fill_col(rgb:u32)->u32 {((rgb&255)<<16)|(rgb&0xff00)|((rgb>>16)&255)}
unsafe fn fill(d:H,r:Rect,c:u32){if r.r<=r.l||r.b<=r.t{return}let b=CreateSolidBrush(fill_col(c));FillRect(d,&r,b);DeleteObject(b);}
unsafe fn round(d:H,r:Rect,c:u32,edge:u32,diam:i32){let p=CreatePen(0,1,fill_col(edge));let b=CreateSolidBrush(fill_col(c));let po=SelectObject(d,p);let bo=SelectObject(d,b);RoundRect(d,r.l,r.t,r.r,r.b,diam,diam);SelectObject(d,bo);SelectObject(d,po);DeleteObject(b);DeleteObject(p);}
unsafe fn stroke(d:H,coords:&[(i32,i32)],c:u32,width:i32){if coords.len()<2{return}let p=CreatePen(0,width,fill_col(c));let old=SelectObject(d,p);MoveToEx(d,coords[0].0,coords[0].1,null_mut());for &(x,y) in &coords[1..]{LineTo(d,x,y);}SelectObject(d,old);DeleteObject(p);}
unsafe fn oval(d:H,r:Rect,c:u32,bg:Option<u32>,width:i32){let p=CreatePen(0,width,fill_col(c));let b=bg.map(|k|CreateSolidBrush(fill_col(k))).unwrap_or_else(||GetStockObject(5));let op=SelectObject(d,p);let ob=SelectObject(d,b);Ellipse(d,r.l,r.t,r.r,r.b);SelectObject(d,ob);SelectObject(d,op);DeleteObject(p);if bg.is_some(){DeleteObject(b);}}
const OPEN:i32=1;const EXIT:i32=2;const COPY:i32=3;const RESET:i32=4;const FLY:i32=5;const ORBIT:i32=6;const TEXTURE:i32=7;const GRID:i32=8;const SPRAY:i32=9;const HELP:i32=10;const ABOUT:i32=11;const DEFAULTS:i32=12;
const DARK:i32=20;const LIGHT:i32=21;const ACC:i32=30;const BG:i32=40;const SENS:i32=50;const SPEED:i32=60;
const EXPORT:i32=13;const DETAILS:i32=14;const TOP:i32=1000;const MINWIN:i32=1010;const MAXWIN:i32=1011;const CLOSEWIN:i32=1012;
const ACCENTS:[(u32,u32);5]=[(0xe0dfdd,0x44423e),(0x64a7ff,0x145fc8),(0xbf9cff,0x7245c3),(0x55d4bf,0x007568),(0xf5b783,0xaa4d14)];
const BGS:[u32;4]=[0,0x252423,0xc6c4c1,0x202d3a];
const RATE:[f32;3]=[0.55,1.0,1.85];
#[derive(Clone)]struct Pref{light:bool,accent:usize,bg:usize,sens:usize,speed:usize,tex:bool,grid:bool,egg:bool}
impl Default for Pref{fn default()->Self{Self{light:false,accent:0,bg:0,sens:1,speed:1,tex:true,grid:true,egg:true}}}
impl Pref{
fn paths()->Vec<PathBuf>{let mut v=vec![];if let Ok(p)=std::env::current_exe(){v.push(p.with_file_name("BroodanViewer.ini"));}if let Some(p)=std::env::var_os("LOCALAPPDATA"){v.push(Path::new(&p).join("Broodan Viewer").join("settings.ini"));}v}
fn legacy_paths()->Vec<PathBuf>{let mut v=vec![];if let Ok(p)=std::env::current_exe(){v.push(p.with_file_name("BrudanViewer.ini"));}if let Some(p)=std::env::var_os("LOCALAPPDATA"){v.push(Path::new(&p).join("Brudan Viewer").join("settings.ini"));}v}
fn load()->Self{let mut v=Self::default();for p in Self::paths().into_iter().chain(Self::legacy_paths()){if let Ok(s)=std::fs::read_to_string(p){let ver=s.lines().any(|l|l=="style=2");for l in s.lines(){if let Some((key,val))=l.split_once('='){let n=val.parse::<usize>().unwrap_or(0);match key.trim(){"light"=>v.light=n==1,"accent"=>v.accent=if ver{n.min(4)}else if n==0{0}else{(n+1).min(4)},"bg"=>v.bg=n.min(3),"sensitivity"=>v.sens=n.min(2),"speed"=>v.speed=n.min(2),"textures"=>v.tex=n!=0,"grid"=>v.grid=n!=0,"easter_egg"=>v.egg=n!=0,_=>{}}}}break}} v}
fn save(&self){let s=format!("style=2\nlight={}\naccent={}\nbg={}\nsensitivity={}\nspeed={}\ntextures={}\ngrid={}\neaster_egg={}\n",self.light as u8,self.accent,self.bg,self.sens,self.speed,self.tex as u8,self.grid as u8,self.egg as u8);for p in Self::paths(){if let Some(d)=p.parent(){let _=std::fs::create_dir_all(d);}if std::fs::write(p,&s).is_ok(){break}}}
fn background(&self)->u32{if self.bg>0{BGS[self.bg]}else if self.light{0xe8e7e4}else{0x1b1a19}}
fn palette(&self)->Colors{let (ad,al)=ACCENTS[self.accent];if self.light{Colors{root:0xf3f2ef,well:0xfaf9f7,border:0xd4d2ce,ink:0x272623,hint:0x696864,soft:0xe5e3df,hot:0xe0ded9,acc:al}}else{Colors{root:0x1d1c1b,well:0x181817,border:0x353331,ink:0xe5e4e2,hint:0xa8a7a4,soft:0x2d2c2a,hot:0x302e2b,acc:ad}}}
}
#[derive(Copy,Clone)]struct Colors{root:u32,well:u32,border:u32,ink:u32,hint:u32,soft:u32,hot:u32,acc:u32}
struct State{main:H,vp:H,app:Option<App>,pre:Pref,sc:f32,fonts:[H;5],fly:bool,mouse:u32,last:Pt,keys:[bool;256],hover:i32,timer:Instant,fast_until:Instant,interval:u32,shown:bool,last_ui:String,notice:Option<(String,Instant)>,lastpath:Option<PathBuf>,modal:bool,w:i32,h:i32,maximized:bool,chrome_down:i32}
static mut S:*mut State=null_mut();
const LABEL:[&str;4]=["Файл","Правка","Вигляд","Довідка"];
const MENU_X:[i32;5]=[12,65,136,199,276];
impl State{
fn u(&self,x:i32)->i32{(x as f32*self.sc).round() as i32}
fn r(&self,q:Rect)->Rect{rc(self.u(q.l),self.u(q.t),self.u(q.r),self.u(q.b))}
fn dims(&self)->(i32,i32){((self.w as f32/self.sc) as i32,(self.h as f32/self.sc) as i32)}
fn caption_buttons(&self)->[(i32,Rect);3]{let w=(self.w as f32/self.sc).ceil()as i32;[(MINWIN,rc(w-138,0,w-92,35)),(MAXWIN,rc(w-92,0,w-46,35)),(CLOSEWIN,rc(w-46,0,w,35))]}
fn side(&self)->i32{if self.dims().0>=770{188}else{62}}
fn model_rect(&self)->Rect{let(w,h)=self.dims();rc(self.side()+12,95,w-15,h-15)}
// Physical right and bottom insets are identical even when DPI conversion rounds
// the logical client width/height differently by a pixel.
fn game_px(&self)->Rect{self.content_px()}
fn model_px(&self)->Rect{if self.in_game(){return self.game_px()}let mut r=self.r(self.model_rect());r.r=self.w-self.u(15);r.b=self.h-self.u(15);r}
fn content_px(&self)->Rect{rc(self.u(self.side()),self.u(35),self.w-self.u(6),self.h-self.u(6))}
fn logical(&self,x:i32)->i32{(x as f32/self.sc).floor() as i32}
fn in_game(&self)->bool{self.app.as_ref().is_some_and(|a|a.game_active())}
fn status_text(&self)->std::borrow::Cow<'_,str>{if let Some(a)=self.app.as_ref().filter(|a|a.game_active()){return a.game_status().into()}self.notice.as_ref().map(|n|n.0.as_str()).or_else(||self.app.as_ref().map(|a|a.status())).unwrap_or("").into()}
fn status_stats(&self)->&str{if self.in_game(){""}else{self.app.as_ref().map(|a|a.stats()).unwrap_or("")}}
fn status_split(&self)->bool{self.notice.is_none()&&!self.status_stats().is_empty()&&self.dims().0>=940&&self.status_text().chars().count()<50}
fn status_rect(&self)->Rect{let w=self.dims().0;rc(self.side()+12,45,if self.status_split(){w-365}else{w-19},65)}
fn boxs(&self)->Vec<(i32,Rect)>{let side=self.side();let mut v=self.caption_buttons().to_vec();for i in 0..4{v.push((TOP+i as i32,rc(MENU_X[i],5,MENU_X[i+1]-2,32)));}if !self.in_game()&&(self.app.is_some()||self.notice.is_some()){v.push((DETAILS,self.status_rect()));}for(id,y)in [(OPEN,120),(ORBIT,205),(FLY,244),(RESET,283),(TEXTURE,371),(GRID,410)]{if y+34<self.dims().1-8{v.push((id,rc(11,y,side-9,y+34)));}}if !self.in_game()&&!self.shown&&!self.app.as_ref().is_some_and(|a|a.loading()){let q=self.model_rect();let x=(q.l+q.r)/2;let y=(q.t+q.b)/2;v.push((OPEN,rc(x-96,y+61,x+96,y+98)));}v}
fn hit(&self,x:i32,y:i32)->i32{let(x,y)=(self.logical(x),self.logical(y));self.boxs().iter().find_map(|(id,r)|inside(*r,x,y).then_some(*id)).unwrap_or(0)}
unsafe fn text(&self,d:H,s:&str,r:Rect,c:u32,font:usize,align:u32){if r.r<=r.l||r.b<=r.t{return}let mut rr=self.r(r);let t=wide(s);let old=SelectObject(d,self.fonts[font]);SetTextColor(d,fill_col(c));SetBkMode(d,1);DrawTextW(d,t.as_ptr(),(t.len()-1) as i32,&mut rr,align|4|32|0x8000|0x800);SelectObject(d,old);}
unsafe fn line(&self,d:H,points:&[(i32,i32)],color:u32,thick:i32){let p:Vec<_>=points.iter().map(|&(x,y)|(self.u(x),self.u(y))).collect();stroke(d,&p,color,self.u(thick).max(1));}
unsafe fn icon(&self,d:H,id:i32,x:i32,y:i32,col:u32){let line=|pts:&[(i32,i32)]|{let v:Vec<_>=pts.iter().map(|&(a,b)|(a+x,b+y)).collect();self.line(d,&v,col,2)};match id{
OPEN=>{line(&[(1,6),(1,3),(8,3),(10,6),(18,6),(18,9)]);line(&[(1,7),(1,17),(16,17),(20,9),(5,9),(2,16)])},
ORBIT=>{oval(d,self.r(rc(x+1,y+5,x+20,y+16)),col,None,self.u(2));oval(d,self.r(rc(x+7,y+7,x+13,y+13)),col,Some(col),1);line(&[(16,3),(19,6),(15,7)])},
FLY=>{line(&[(1,9),(19,2),(14,18),(10,12),(1,9)]);line(&[(10,12),(16,5)])},
RESET=>{line(&[(1,7),(1,2),(6,2)]);line(&[(13,2),(18,2),(18,7)]);line(&[(18,13),(18,18),(13,18)]);line(&[(6,18),(1,18),(1,13)]);oval(d,self.r(rc(x+7,y+7,x+13,y+13)),col,None,1)},
TEXTURE=>{line(&[(10,1),(18,5),(18,15),(10,19),(2,15),(2,5),(10,1)]);line(&[(2,5),(10,10),(18,5)]);line(&[(10,10),(10,19)])},
GRID=>{for a in [3,10,17]{line(&[(a,2),(a,18)]);line(&[(2,a),(18,a)])}},
_=>()}}
unsafe fn repaint(&self){InvalidateRect(self.main,null(),0);}
unsafe fn theme(&mut self){let bg=self.pre.background();let c=self.pre.palette();let rgb=|col:u32|[((col>>16)&255) as f32/255.,((col>>8)&255)as f32/255.,(col&255)as f32/255.];if let Some(a)=&mut self.app{a.set_background(rgb(bg));a.set_game_palette([rgb(c.well),rgb(c.root),rgb(c.border),rgb(c.hint)]);a.set_textures(self.pre.tex);a.set_grid(self.pre.grid);}let dark=(!self.pre.light)as i32;DwmSetWindowAttribute(self.main,20,&dark as *const _ as *const _,4);
let border=fill_col(self.pre.palette().border);DwmSetWindowAttribute(self.main,34,&border as *const _ as *const _,4);let corner=2u32;DwmSetWindowAttribute(self.main,33,&corner as *const _ as *const _,4);self.repaint();}
}
impl State{
unsafe fn paint(&self,d:H){
let c=self.pre.palette();let (w,h)=self.dims();let side=self.side();
fill(d,rc(0,0,self.w,self.h),c.root);
// App menu lives in the same plane as the navigation rail.
for (i,s) in LABEL.iter().enumerate(){let b=rc(MENU_X[i],5,MENU_X[i+1]-2,32);if self.hover==TOP+i as i32{round(d,self.r(b),c.soft,c.soft,self.u(8));}self.text(d,s,b,c.hint,1,1);}
if w>=745 {self.text(d,"Broodan Viewer",rc(w/2-80,1,w/2+80,35),c.hint,2,1);}
for(id,r) in self.caption_buttons(){let hot=self.hover==id;let press=self.chrome_down==id;let color=if id==CLOSEWIN&&hot {0xffffff}else{c.ink};
if hot||press {fill(d,self.r(r),if id==CLOSEWIN{if press{0xa2292b}else{0xc42b2c}}else{if press{c.hot}else{c.soft}});}
let x=(r.l+r.r)/2;let y=17;
match id{MINWIN=>self.line(d,&[(x-5,y),(x+5,y)],color,1),MAXWIN if self.maximized=>{self.line(d,&[(x-3,y-5),(x+5,y-5),(x+5,y+3),(x+2,y+3)],color,1);self.line(d,&[(x-6,y-2),(x+2,y-2),(x+2,y+6),(x-6,y+6),(x-6,y-2)],color,1);},MAXWIN=>self.line(d,&[(x-5,y-5),(x+5,y-5),(x+5,y+5),(x-5,y+5),(x-5,y-5)],color,1),_=>{self.line(d,&[(x-5,y-5),(x+5,y+5)],color,1);self.line(d,&[(x+5,y-5),(x-5,y+5)],color,1);}}}

// Brand mark: neutral by default; it follows the optional accent setting.
let x=20;let y=59;let a=c.acc;let b=rc(x-3,y-3,x+29,y+29);
round(d,self.r(b),c.hot,c.hot,self.u(9));self.line(d,&[(x+2,y+10),(x+24,y+10)],a,2);self.line(d,&[(x+5,y+9),(x+8,y+3),(x+18,y+3),(x+21,y+9)],a,2);self.line(d,&[(x+4,y+14),(x+12,y+14),(x+11,y+18),(x+7,y+18),(x+4,y+14),(x+13,y+14),(x+21,y+14),(x+19,y+18),(x+15,y+18),(x+13,y+14)],a,2);
if side>100 {self.text(d,"Broodan",rc(60,54,side-8,76),c.ink,3,0);self.text(d,"MODEL VIEWER",rc(60,76,side-8,91),c.hint,0,0);}
if side>100{for (s,y)in[("НАВІГАЦІЯ",178),("ВІДОБРАЖЕННЯ",344)]{if y+18<h-8{self.text(d,s,rc(20,y,side-8,y+18),c.hint,0,0);}}}
for(id,b) in self.boxs(){if id>=TOP||b.l>side||id==OPEN&&b.l!=11{continue}
let inactive=self.in_game()&&matches!(id,ORBIT|FLY|RESET);let active=!inactive&&match id{ORBIT=>!self.fly, FLY=>self.fly,_=>false};let hot=id==self.hover&&!inactive;
let label=match id{OPEN=>"Відкрити…",ORBIT=>"Орбіта",FLY=>"Політ",RESET=>"У кадр",TEXTURE=>"Текстури",GRID=>"Сітка",_=>""};
let bg=if id==OPEN||active {c.hot}else if hot{c.soft}else{c.root};
if id==OPEN||active||hot {round(d,self.r(b),bg,if id==OPEN{c.border}else{bg},self.u(10));}
if active{round(d,self.r(rc(b.l+2,b.t+10,b.l+5,b.b-10)),a,a,self.u(3));}
self.icon(d,id,b.l+10,b.t+7,if inactive{c.hint}else if id==OPEN||active{a}else{c.ink});if side>100{self.text(d,label,rc(b.l+43,b.t,b.r-23,b.b),if inactive{c.hint}else if active{a}else{c.ink},if active||id==OPEN{2}else{1},0);if id==GRID||id==TEXTURE{let on=if id==GRID{self.pre.grid}else{self.pre.tex};let cx=b.r-12;let cy=(b.t+b.b)/2;oval(d,self.r(rc(cx-3,cy-3,cx+4,cy+4)),if on{a}else{c.border},if on{Some(a)}else{None},1);}}}
round(d,self.content_px(),if self.in_game(){c.root}else{c.well},if self.in_game(){c.root}else{c.border},self.u(18));
if self.in_game(){return}
let title=if self.in_game(){"Broodan Flight"}else{self.app.as_ref().filter(|x|x.loaded()).map(|a|a.title()).unwrap_or("Робочий простір")};
// Compact status and statistics in the existing header, not an extra footer.
let st=self.status_text();
let stats=self.status_stats();
let show_stats=self.status_split();
if self.hover==DETAILS {round(d,self.r(self.status_rect()),c.soft,c.soft,self.u(6));}
let status_r=if show_stats{w-365}else{w-19};
let status_col=if self.app.as_ref().is_some_and(|a|a.loading()){0xe3a229}else{c.acc};
oval(d,self.r(rc(side+17,54,side+24,61)),status_col,Some(status_col),1);
self.text(d,if st.is_empty(){"Готово"}else{st.as_ref()},rc(side+31,48,status_r,67),c.hint,0,0);
if show_stats{self.text(d,stats,rc(w-358,43,w-19,63),c.hint,0,2);}
self.text(d,title,rc(side+17,65,w-148,90),c.ink,3,0);
if w>660 {let pill=rc(w-129,59,w-21,82);round(d,self.r(pill),c.soft,c.border,self.u(16));let(cx,cy)=(pill.l+14,70);oval(d,self.r(rc(cx-3,cy-3,cx+4,cy+4)),a,Some(a),1);self.text(d,if self.in_game(){"B / ESC"}else if self.fly{"ПОЛІТ"}else{"ОРБІТА"},rc(pill.l+25,pill.t,pill.r-4,pill.b),c.hint,0,0);}
let q=self.model_rect();
if !self.shown {let bg=self.pre.background();let islite=(((bg>>16)&255)*3+((bg>>8)&255)*6+(bg&255))>1250;
let fg=if islite{0x302f2c}else{0xe5e4e2};let mute=if islite{0x696764}else{0xa7a5a2};let tile=if islite{0xdcdad6}else{0x2a2927};let line=if islite{0x797773}else{0xb4b1ad};round(d,self.model_px(),bg,c.border,self.u(12));let x=(q.l+q.r)/2;let y=(q.t+q.b)/2;
let sz=if q.b-q.t<240{18}else{27};
let cy=y-49;let iso=[(x,cy-sz),(x+sz,cy-sz/2),(x+sz,cy+sz/2),(x,cy+sz),(x-sz,cy+sz/2),(x-sz,cy-sz/2),(x,cy-sz)];
self.line(d,&iso,line,2);self.line(d,&[(x-sz,cy-sz/2),(x,cy+2),(x+sz,cy-sz/2)],line,2);self.line(d,&[(x,cy+2),(x,cy+sz)],line,2);
let loading=self.app.as_ref().is_some_and(|a|a.loading());
self.text(d,if loading{"Відкриваємо модель…"}else{"Перетягни 3D-модель сюди"},rc(q.l+8,y-9,q.r-8,y+21),fg,4,1);
self.text(d,"FBX   ·   GLB   ·   glTF   ·   OBJ",rc(q.l+8,y+26,q.r-8,y+50),mute,1,1);
if !loading{let b=rc(x-96,y+61,x+96,y+98);round(d,self.r(b),if self.hover==OPEN {c.hot}else{tile},line,self.u(11));self.text(d,"Вибрати файл…",b,if self.hover==OPEN{c.ink}else{fg},2,1);}}

}
}
fn cmd_label(id:i32)->&'static str{match id{OPEN=>"Відкрити…",EXPORT=>"Зберегти як…",EXIT=>"Вийти",COPY=>"Копіювати назву й статистику",RESET=>"Показати модель цілком",FLY=>"Вільний політ",ORBIT=>"Орбіта",TEXTURE=>"Текстури моделі",GRID=>"Сітка координат",SPRAY=>"Ефект на клавішу R",HELP=>"Керування",ABOUT=>"Про Broodan Viewer",DEFAULTS=>"Скинути налаштування",DARK=>"Темна",LIGHT=>"Світла",30=>"Нейтральний",31=>"Синій",32=>"Фіолетовий",33=>"М’ятний",34=>"Бурштиновий",40=>"Відповідно до теми",41=>"Графіт",42=>"Світлий попіл",43=>"Синій графіт",50|60=>"Низька",51|61=>"Звичайна",52|62=>"Висока",90=>"Тема",91=>"Акцент",92=>"Фон сцени",93=>"Чутливість миші",94=>"Швидкість польоту",_=>""}}
fn shortcut(id:i32)->&'static str{match id{OPEN=>"Ctrl+O",EXPORT=>"Ctrl+Shift+S",COPY=>"Ctrl+C",EXIT=>"Alt+F4",RESET=>"F",FLY=>"2",ORBIT=>"1",GRID=>"G",TEXTURE=>"T",HELP=>"F1",_=>""}}
fn checked(s:&State,id:i32)->bool{match id{FLY=>s.fly,ORBIT=>!s.fly,TEXTURE=>s.pre.tex,GRID=>s.pre.grid,SPRAY=>s.pre.egg,LIGHT=>s.pre.light,DARK=>!s.pre.light,30..=34=>id==30+s.pre.accent as i32,40..=43=>id==40+s.pre.bg as i32,50..=52=>id==50+s.pre.sens as i32,60..=62=>id==60+s.pre.speed as i32,_=>false}}
unsafe fn stop_inputs(){if S.is_null(){return}(*S).keys.fill(false);(*S).mouse=0;if let Some(a)=(*S).app.as_mut(){a.spray(false);}if GetCapture()!=0{ReleaseCapture();}}
// One compact, theme-owned popup and optional adjacent child panel. It uses
// Win32 mouse capture/focus rather than placing controls over the OpenGL child.
const POP_CLASS:&str="BroodanViewerMenu2";
const SYS_RESTORE:i32=0xf120;const SYS_MOVE:i32=0xf010;const SYS_SIZE:i32=0xf000;const SYS_MIN:i32=0xf020;const SYS_MAX:i32=0xf030;const SYS_CLOSE:i32=0xf060;
fn menu_items(i:i32)->Vec<i32>{match i{0=>vec![OPEN,EXPORT],1=>vec![COPY,RESET,0,93,94,SPRAY,0,DEFAULTS],2=>vec![ORBIT,FLY,0,TEXTURE,GRID,0,90,91,92],3=>vec![HELP,ABOUT],_=>vec![SYS_RESTORE,SYS_MOVE,SYS_SIZE,SYS_MIN,SYS_MAX,0,SYS_CLOSE]}}
fn submenu(id:i32)->Vec<i32>{match id{90=>vec![DARK,LIGHT],91=>vec![30,31,32,33,34],92=>vec![40,41,42,43],93=>vec![50,51,52],94=>vec![60,61,62],_=>vec![]}}
fn menu_disabled(s:&State,id:i32)->bool{match id{0=>true,EXPORT=>!s.app.as_ref().is_some_and(|a|a.loaded()&&!a.loading()),RESET|FLY|ORBIT=>s.in_game(),SYS_RESTORE=>!s.maximized,SYS_MOVE|SYS_SIZE|SYS_MAX=>s.maximized,_=>false}}
fn menu_name(id:i32)->&'static str{match id{SYS_RESTORE=>"Відновити",SYS_MOVE=>"Перемістити",SYS_SIZE=>"Змінити розмір",SYS_MIN=>"Згорнути",SYS_MAX=>"Розгорнути",SYS_CLOSE=>"Закрити",_=>cmd_label(id)}}
fn menu_shortcut(id:i32)->&'static str{if id==SYS_CLOSE{"Alt+F4"}else{shortcut(id)}}
fn menu_h(a:&[i32])->i32{12+a.iter().map(|x|if *x==0{9}else{29}).sum::<i32>()}
fn rows(a:&[i32],p:Rect)->Vec<(i32,Rect)>{let mut y=p.t+6;let mut out=vec![];for &id in a{let h=if id==0{9}else{29};out.push((id,rc(p.l+5,y,p.r-5,y+h)));y+=h;}out}
fn menu_item_at(a:&[i32],panel:Rect,x:i32,y:i32)->Option<usize>{rows(a,panel).iter().position(|(id,r)|*id!=0&&inside(*r,x,y))}
unsafe fn paint_menu_panel(s:&State,d:H,p:Rect,a:&[i32],selected:Option<usize>){
let c=s.pre.palette();let bg=if s.pre.light{0xf8f7f5}else{0x242321};
round(d,s.r(p),bg,c.border,s.u(12));
for (i,(id,r)) in rows(a,p).into_iter().enumerate(){let cy=(r.t+r.b)/2;
if id==0{fill(d,s.r(rc(r.l+9,cy,r.r-9,cy+1)),c.border);continue}
let disabled=menu_disabled(s,id);if selected==Some(i)&&!disabled{round(d,s.r(rc(r.l,r.t+1,r.r,r.b-1)),c.hot,c.hot,s.u(8));}
if checked(s,id){s.line(d,&[(r.l+7,cy),(r.l+11,cy+4),(r.l+18,cy-4)],c.acc,2);}
let shortcut=menu_shortcut(id);let sub=!submenu(id).is_empty();let end=if sub{r.r-25}else if !shortcut.is_empty(){r.r-92}else{r.r-8};
s.text(d,menu_name(id),rc(r.l+27,r.t,end,r.b),if disabled{c.hint}else{c.ink},1,0);
if sub{s.line(d,&[(r.r-15,cy-4),(r.r-11,cy),(r.r-15,cy+4)],if disabled{c.hint}else{c.ink},1);}
else if !shortcut.is_empty(){s.text(d,shortcut,rc(r.r-90,r.t,r.r-11,r.b),c.hint,0,2);}
}}
#[derive(Default)]struct MenuState{window:H,origin:Pt,work:Rect,items:Vec<i32>,parent:Rect,subitems:Vec<i32>,child:Rect,hover:Option<usize>,subhover:Option<usize>,opened:Option<usize>,which:i32,armed:bool,done:bool,choice:i32,exit_to:Option<i32>}
static mut MENU:*mut MenuState=null_mut();
fn menu_geometry(a:&[i32],b:&[i32],origin:Pt,work:Rect,parent_row:Option<usize>,sc:f32)->(Rect,Rect,Rect){
let u=|x:i32|(x as f32*sc).round()as i32;let wu=u(330);let sw=u(210);let ph=u(menu_h(a));let sh=u(menu_h(b));let clamp=|v:i32,lo:i32,hi:i32|v.clamp(lo,hi.max(lo));
let px=clamp(origin.x,work.l,work.r-wu);let py=clamp(origin.y,work.t,work.b-ph);
if b.is_empty(){return(rc(px,py,px+wu,py+ph),rc(0,0,330,menu_h(a)),Rect::default())}
let to_right=px+wu+sw-u(1)<=work.r||px-sw+u(1)<work.l;
let sx=if to_right{clamp(px+wu-u(1),work.l,work.r-sw)}else{clamp(px-sw+u(1),work.l,work.r-sw)};
let row=parent_row.and_then(|i|rows(a,rc(0,0,330,menu_h(a))).get(i).map(|(_,r)|r.t)).unwrap_or(6);
let sy=clamp(py+u(row-6),work.t,work.b-sh);
let union=rc(px.min(sx),py.min(sy),(px+wu).max(sx+sw),(py+ph).max(sy+sh));let f=|x:i32|(x as f32/sc).round()as i32;
let q=rc(f(px-union.l),f(py-union.t),f(px-union.l)+330,f(py-union.t)+menu_h(a));let t=rc(f(sx-union.l),f(sy-union.t),f(sx-union.l)+210,f(sy-union.t)+menu_h(b));(union,q,t)
}
unsafe fn menu_reflow(){if MENU.is_null()||S.is_null(){return}let m=&mut *MENU;let s=&*S;let (r,p,c)=menu_geometry(&m.items,&m.subitems,m.origin,m.work,m.opened,s.sc);m.parent=p;m.child=c;let h=m.window;if h==0{return}let p=s.r(p);let rgn=CreateRoundRectRgn(p.l,p.t,p.r+1,p.b+1,s.u(12),s.u(12));if !m.subitems.is_empty(){let c=s.r(c);let b=CreateRoundRectRgn(c.l,c.t,c.r+1,c.b+1,s.u(12),s.u(12));CombineRgn(rgn,rgn,b,2);DeleteObject(b);}SetWindowPos(h,0,r.l,r.t,r.r-r.l+1,r.b-r.t+1,0x14);if SetWindowRgn(h,rgn,1)==0{DeleteObject(rgn);}InvalidateRect(h,null(),0);}
unsafe fn menu_open_sub(idx:usize){let m=&mut *MENU;if m.opened==Some(idx){return}m.opened=Some(idx);m.subhover=None;m.subitems=submenu(m.items[idx]);if m.subitems.is_empty(){m.opened=None;}menu_reflow();}
unsafe fn menu_hide_sub(){let m=&mut *MENU;if m.opened.is_some(){m.opened=None;m.subitems.clear();m.subhover=None;menu_reflow();}}
unsafe fn menu_exit(choice:i32){if !MENU.is_null(){(*MENU).choice=choice;(*MENU).done=true;PostMessageW((*MENU).window,0x8001,0,0);}}
unsafe fn menu_move(x:i32,y:i32){let m=&mut *MENU;let s=&*S;let(x,y)=(s.logical(x),s.logical(y));
if !m.subitems.is_empty()&&inside(m.child,x,y){m.subhover=menu_item_at(&m.subitems,m.child,x,y);InvalidateRect(m.window,null(),0);return}
if inside(m.parent,x,y){m.hover=menu_item_at(&m.items,m.parent,x,y);m.subhover=None;let i=m.hover;if let Some(i)=i{if !submenu(m.items[i]).is_empty(){menu_open_sub(i);}else{menu_hide_sub();}}InvalidateRect((*MENU).window,null(),0);return}
if m.which>=0&&m.which<4{let mut p=Pt{x:s.u(x),y:s.u(y)};ClientToScreen(m.window,&mut p);ScreenToClient(s.main,&mut p);let id=s.hit(p.x,p.y);if id>=TOP&&id<TOP+4&&id!=TOP+m.which{m.exit_to=Some(id-TOP);menu_exit(0);}}}
fn next_entry(s:&State,a:&[i32],cur:Option<usize>,dir:i32)->Option<usize>{if a.is_empty(){return None}let n=a.len()as i32;let start=cur.map(|i|i as i32).unwrap_or(if dir>0{-1}else{0});for i in 1..=n{let j=(start+i*dir).rem_euclid(n)as usize;if !menu_disabled(s,a[j]){return Some(j)}}None}
unsafe fn menu_activate(sub:bool,idx:usize){let m=&mut *MENU;let s=&*S;let id=if sub{m.subitems[idx]}else{m.items[idx]};if menu_disabled(s,id){return}if !sub&&!submenu(id).is_empty(){menu_open_sub(idx);(*MENU).subhover=next_entry(&*S,&(*MENU).subitems,None,1);InvalidateRect((*MENU).window,null(),0);}else{menu_exit(id);}}
unsafe extern "system" fn menu_wnd(h:H,msg:u32,w:usize,l:isize)->isize{
if MENU.is_null()||S.is_null(){return DefWindowProcW(h,msg,w,l)}let m=&mut *MENU;let s=&*S;
match msg{0x21=>return 1,0x14=>return 1,0xf=>{let mut ps:Paint=zeroed();let dc=BeginPaint(h,&mut ps);let mut r=Rect::default();GetClientRect(h,&mut r);let mem=CreateCompatibleDC(dc);let bm=CreateCompatibleBitmap(dc,r.r.max(1),r.b.max(1));let old=if mem!=0&&bm!=0{SelectObject(mem,bm)}else{0};let d=if old!=0{mem}else{dc};
fill(d,r,s.pre.palette().well);paint_menu_panel(s,d,m.parent,&m.items,m.opened.or(m.hover));if !m.subitems.is_empty(){paint_menu_panel(s,d,m.child,&m.subitems,m.subhover);}if old!=0{BitBlt(dc,0,0,r.r,r.b,mem,0,0,0xCC0020);SelectObject(mem,old);}if bm!=0{DeleteObject(bm);}if mem!=0{DeleteDC(mem);}EndPaint(h,&ps);return 0},
0x200=>{let p=mouse_xy(l);menu_move(p.x,p.y);return 0},
0x201|0x204=>{let p=mouse_xy(l);let(x,y)=(s.logical(p.x),s.logical(p.y));if !inside(m.parent,x,y)&&(m.subitems.is_empty()||!inside(m.child,x,y)){let mut q=p;ClientToScreen(h,&mut q);ScreenToClient(s.main,&mut q);let id=s.hit(q.x,q.y);if m.which>=0&&m.which<4&&id>=TOP&&id<TOP+4&&id!=TOP+m.which{m.exit_to=Some(id-TOP);}menu_exit(0);}else{m.armed=true;menu_move(p.x,p.y);}return 0},
0x202|0x205=>{if !m.armed{return 0}m.armed=false;let p=mouse_xy(l);let(x,y)=(s.logical(p.x),s.logical(p.y));if !m.subitems.is_empty()&&inside(m.child,x,y){if let Some(i)=menu_item_at(&m.subitems,m.child,x,y){menu_activate(true,i)}}else if let Some(i)=menu_item_at(&m.items,m.parent,x,y){menu_activate(false,i)}else if !inside(m.parent,x,y){menu_exit(0);}return 0},
0x100|0x104=>{if msg==0x104&&w==115{menu_exit(SYS_CLOSE);return 0}match w{27|18=>menu_exit(0),38|40=>{let dir=if w==40{1}else{-1};if m.subhover.is_some(){m.subhover=next_entry(s,&m.subitems,m.subhover,dir);}else{m.hover=next_entry(s,&m.items,m.hover,dir);menu_hide_sub();}InvalidateRect(h,null(),0);},39=>{if let Some(i)=m.hover{if !submenu(m.items[i]).is_empty(){menu_activate(false,i)}else if m.which>=0&&m.which<4{m.exit_to=Some((m.which+1)%4);menu_exit(0);}}else if m.which>=0&&m.which<4{m.exit_to=Some((m.which+1)%4);menu_exit(0);}},37=>{if m.opened.is_some(){menu_hide_sub();}else if m.which>=0&&m.which<4{m.exit_to=Some((m.which+3)%4);menu_exit(0);}},13|32=>{if let Some(i)=m.subhover{menu_activate(true,i)}else if let Some(i)=m.hover{menu_activate(false,i)}},_=>{}}return 0},
0x215|0x08|0x10|0x1f=>{menu_exit(0);return 0},
0x8001=>return 0,_=>{}}
DefWindowProcW(h,msg,w,l)}
unsafe fn show_menu(which:i32,origin:Pt)->(i32,Option<i32>){if !MENU.is_null()||S.is_null(){return (0,None)}let s=&*S;let h=s.main;let work=workarea(MonitorFromWindow(h,2)).map(|i|i.work).unwrap_or(rc(origin.x-400,origin.y-400,origin.x+800,origin.y+700));let mut st=Box::new(MenuState{origin,work,items:menu_items(which),which,..Default::default()});MENU=&mut *st;
let cls=wide(POP_CLASS);let title=wide("");let pop=CreateWindowExW(0x88,cls.as_ptr(),title.as_ptr(),0x80000000,origin.x,origin.y,1,1,h,0,GetModuleHandleW(null()),null_mut());if pop==0{MENU=null_mut();return (0,None)}st.window=pop;let focus=GetFocus();(*S).modal=true;menu_reflow();ShowWindow(pop,5);SetFocus(pop);SetCapture(pop);UpdateWindow(pop);
let mut msg:Msg=zeroed();let mut quit=None;while !st.done{let r=GetMessageW(&mut msg,0,0,0);if r<=0{if r==0{quit=Some(msg.wp as i32)}break}TranslateMessage(&msg);DispatchMessageW(&msg);}
let result=(st.choice,st.exit_to);MENU=null_mut();if GetCapture()==pop{ReleaseCapture();}DestroyWindow(pop);if !S.is_null(){(*S).modal=false;if focus!=0{SetFocus(focus);}else{SetFocus(h);}}if let Some(code)=quit{PostQuitMessage(code);}result}
unsafe fn popup(mut i:i32){if S.is_null()||(*S).modal||!(0..4).contains(&i){return}stop_inputs();loop{let h=(*S).main;let mut p=Pt{x:(*S).u(MENU_X[i as usize]),y:(*S).u(33)};ClientToScreen(h,&mut p);(*S).hover=TOP+i;(*S).repaint();let(id,next)=show_menu(i,p);if S.is_null(){return}(*S).hover=0;(*S).repaint();if let Some(n)=next{i=n;continue}if id==SYS_CLOSE{PostMessageW(h,0x112,SYS_CLOSE as usize,0);}else if id!=0{action(id);}return;}}
unsafe fn copied(s:&str,h:H){if OpenClipboard(h)==0{return}let t=wide(s);let mem=GlobalAlloc(2,t.len()*2);if mem!=0{let p=GlobalLock(mem)as *mut u16;if !p.is_null(){std::ptr::copy_nonoverlapping(t.as_ptr(),p,t.len());GlobalUnlock(mem);EmptyClipboard();if SetClipboardData(13,mem)==0{GlobalFree(mem);}}else{GlobalFree(mem);}}CloseClipboard();}
unsafe fn open_file(){let mut path=vec![0u16;32768];let f=wide("3D моделі (*.fbx; *.glb; *.gltf; *.obj)\0*.fbx;*.glb;*.gltf;*.obj\0FBX\0*.fbx\0glTF / GLB\0*.gltf;*.glb\0Wavefront OBJ\0*.obj\0\0");let title=wide("Відкрити 3D-модель");let mut of:Ofn=zeroed();of.size=std::mem::size_of::<Ofn>()as u32;of.hwnd=(*S).main;of.filter=f.as_ptr();of.index=1;of.file=path.as_mut_ptr();of.maxfile=path.len() as u32;of.caption=title.as_ptr();of.flags=0x00080000|0x1000|0x800|8|4;stop_inputs();(*S).modal=true;let ok=GetOpenFileNameW(&mut of);if S.is_null(){return}(*S).modal=false;if ok!=0{let n=path.iter().position(|c|*c==0).unwrap_or(path.len());load(PathBuf::from(OsString::from_wide(&path[..n])));}}
unsafe fn load(p:PathBuf){fast();(*S).notice=None;let p=if p.is_absolute(){p}else{std::env::current_dir().unwrap_or_default().join(p)};if let Some(a)=(*S).app.as_mut(){a.quit_game();a.open(p.clone());}(*S).lastpath=Some(p);size();}
unsafe fn msg(s:&str){stop_inputs();(*S).modal=true;MessageBoxW((*S).main,wide(s).as_ptr(),wide("Broodan Viewer").as_ptr(),0x40);if !S.is_null(){(*S).modal=false;}}
unsafe fn action(id:i32){if S.is_null(){return}match id {MINWIN=>{ShowWindow((*S).main,6);return},MAXWIN=>{ShowWindow((*S).main,if IsZoomed((*S).main)!=0{9}else{3});return},CLOSEWIN=>{PostMessageW((*S).main,0x10,0,0);return},_=>{}}if id>=TOP{popup(id-TOP);return}
if (*S).in_game()&&matches!(id,RESET|FLY|ORBIT){return}
match id{DETAILS=>{let s=&*S;let st=s.status_text();let st=if st.is_empty(){"Готово"}else{st.as_ref()};let full=if s.status_stats().is_empty(){st.to_owned()}else{format!("{}\n\n{}",st,s.status_stats())};msg(&full);return},OPEN=>{open_file();return},EXPORT=>{save_file();return},EXIT=>{DestroyWindow((*S).main);return},HELP=>{msg("Відкрити: Ctrl+O або перетягни файл у вікно.\n\n1 — орбіта: ліва кнопка обертає, середня пересуває.\nКоліщатко — наближення. F або Home — модель у кадр.\n2 — політ: затисни праву кнопку та веди мишу.\nW/A/S/D — рух, Q/E — вниз/вгору. Shift — швидше.\nПрава кнопка також дає тимчасовий політ в орбіті.\nG — сітка, T — текстури. Esc — назад до орбіти.\n\nЗберегти як… (Ctrl+Shift+S) експортує статичну геометрію, UV,\nколір і базові текстури. Ріг, анімація й повні PBR-матеріали\nне переносяться. Оригінальний файл не змінюється.");return},ABOUT=>{msg("Broodan Viewer   /   1.7\nЛегкий портативний 3D-переглядач для Windows.\n\nFBX · GLB · glTF · OBJ\nФайли відкриваються локально. Інтернет не потрібен.");return},DEFAULTS=>{(*S).pre=Pref::default();},COPY=>{if let Some(a)=(*S).app.as_ref(){copied(&format!("{}\r\n{}\r\n{}",a.title(),a.stats(),a.status()),(*S).main);}return},RESET=>{if let Some(a)=(*S).app.as_mut(){a.reset();}},FLY|ORBIT=>{(*S).fly=id==FLY;if let Some(a)=(*S).app.as_mut(){a.set_fly(id==FLY);}},TEXTURE=>(*S).pre.tex=!(*S).pre.tex,GRID=>(*S).pre.grid=!(*S).pre.grid,SPRAY=>{(*S).pre.egg=!(*S).pre.egg;if !(*S).pre.egg {if let Some(a)=(*S).app.as_mut(){a.spray(false);a.clear_fx();}}},DARK|LIGHT=>(*S).pre.light=id==LIGHT,30..=34=>(*S).pre.accent=(id-ACC) as usize,40..=43=>(*S).pre.bg=(id-BG)as usize,50..=52=>(*S).pre.sens=(id-SENS)as usize,60..=62=>(*S).pre.speed=(id-SPEED)as usize,_=>return}
if !matches!(id,RESET|FLY|ORBIT){(*S).pre.save();(*S).theme();}(*S).repaint();}
unsafe fn save_file(){if !(*S).app.as_ref().is_some_and(|x|x.loaded()&&!x.loading()){return}let f=wide("glTF Binary (*.glb)\0*.glb\0glTF JSON (*.gltf)\0*.gltf\0Wavefront OBJ (*.obj)\0*.obj\0\0");let title=wide("Зберегти модель як");let name=(*S).lastpath.as_ref().and_then(|p|p.file_stem()).and_then(|n|n.to_str()).unwrap_or("Model");let name=wide(&format!("{}-export",name));let mut path=vec![0u16;32768];if name.len()<path.len(){path[..name.len()].copy_from_slice(&name);}let mut o:Ofn=zeroed();o.size=std::mem::size_of::<Ofn>()as u32;o.hwnd=(*S).main;o.filter=f.as_ptr();o.index=1;o.file=path.as_mut_ptr();o.maxfile=path.len()as u32;o.caption=title.as_ptr();o.flags=0x00080000|0x800|8|4|2;let ext=wide("");o.defext=ext.as_ptr();stop_inputs();(*S).modal=true;let ok=GetSaveFileNameW(&mut o);if S.is_null(){return}(*S).modal=false;if ok==0{return}let n=path.iter().position(|&c|c==0).unwrap_or(path.len());let mut p=PathBuf::from(OsString::from_wide(&path[..n]));let ext=match o.index{2=>"gltf",3=>"obj",_=>"glb"};
let provided=p.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase();let adjusted=provided.is_empty();
if adjusted{p.set_extension(ext);}else if provided!=ext{(*S).notice=Some((format!("Обрано .{ext}, але введено .{provided}. Вибери відповідний формат або зміни розширення."),Instant::now()+Duration::from_secs(12)));(*S).repaint();return}
if adjusted&&p.exists(){(*S).modal=true;let ans=MessageBoxW((*S).main,wide(&format!("Файл уже існує:\n{}\n\nЗамінити його?",p.display())).as_ptr(),wide("Підтвердження заміни").as_ptr(),0x134);if S.is_null(){return}(*S).modal=false;if ans!=6{return}}
(*S).notice=None;if let Some(a)=(*S).app.as_mut(){a.export(p);}(*S).repaint();}
unsafe fn size(){if S.is_null(){return}let mut rr=Rect::default();GetClientRect((*S).main,&mut rr);(*S).maximized=IsZoomed((*S).main)!=0;(*S).w=rr.r;(*S).h=rr.b;
if (*S).vp!=0{let r=(*S).model_px();let(w,h)=((r.r-r.l).max(1),(r.b-r.t).max(1));MoveWindow((*S).vp,r.l,r.t,w,h,0);
// The game occupies the existing rounded content card, not any separate header.
if (*S).in_game(){let d=(*S).u(18);let region=CreateRoundRectRgn(0,0,w,h,d,d);if region!=0{if SetWindowRgn((*S).vp,region,1)==0{DeleteObject(region);}}}else{SetWindowRgn((*S).vp,0,1);}
let corner=(*S).u(18) as f32*0.5;if let Some(a)=(*S).app.as_mut(){a.set_game_corner_px(corner);a.resize(w,h);a.needs_paint();}}
(*S).repaint();}
unsafe fn mouse_xy(lp:isize)->Pt{Pt{x:lp as i16 as i32,y:(lp>>16)as i16 as i32}}
unsafe fn fast(){if S.is_null(){return}let s=&mut*S;s.fast_until=Instant::now()+Duration::from_millis(1600);if s.interval!=16{s.interval=16;SetTimer(s.main,1,16,0);}}
unsafe fn mouse(h:H,m:u32,w:usize,l:isize){if h==(*S).vp&&(m!=0x200||(*S).mouse!=0){fast();}let s=&mut *S;let pos=mouse_xy(l);
if s.in_game(){if m==0x20a{return}if h==s.vp{if m==0x201{SetFocus(s.vp);if let Some(a)=&mut s.app{a.game_flap();}s.repaint();}return}}
if m==0x20a{let mut p=pos;ScreenToClient(s.main,&mut p);if s.shown&&inside(s.model_px(),p.x,p.y){if let Some(a)=&mut s.app{a.zoom((w>>16)as i16 as f32/120.);}}return}
if h!=s.vp {
if m==0x201{let id=s.hit(pos.x,pos.y);if (MINWIN..=CLOSEWIN).contains(&id){s.chrome_down=id;SetCapture(h);s.repaint();}else if id!=0{action(id);}}
else if m==0x202&&s.chrome_down!=0{let pressed=s.chrome_down;s.chrome_down=0;let now=s.hit(pos.x,pos.y);ReleaseCapture();s.repaint();if now==pressed{action(pressed);}}
else if m==0x200{let hot=s.hit(pos.x,pos.y);if hot!=s.hover{s.hover=hot;s.repaint();}let mut track=Track{size:std::mem::size_of::<Track>()as u32,flags:2,hwnd:h,hover:0};TrackMouseEvent(&mut track);}
return}
match m{0x201|0x204|0x207=>{s.mouse=match m{0x201=>1,0x204=>2,_=>3};s.last=pos;SetFocus(s.vp);SetCapture(s.vp);if s.mouse==2&&!s.fly{if let Some(a)=&mut s.app{a.set_fly(true);}}},0x202|0x205|0x208=>{let b=match m{0x202=>1,0x205=>2,_=>3};if s.mouse==b{if b==2&&!s.fly{if let Some(a)=&mut s.app{a.set_fly(false);}}s.mouse=0;ReleaseCapture();}},0x200=>{if s.mouse==0{return}let dx=(pos.x-s.last.x)as f32/s.sc*RATE[s.pre.sens];let dy=(pos.y-s.last.y)as f32/s.sc*RATE[s.pre.sens];s.last=pos;if dx==0.&&dy==0.{return}if let Some(a)=&mut s.app{match s.mouse{1 if !s.fly=>a.orbit(dx,dy),1|2=>a.look(dx,dy),_=>a.pan(dx,dy)}}// Wrap at the screen edge only during captured look; preserve unrestricted turns.
if s.mouse==2||s.fly&&s.mouse==1{let mut r=Rect::default();GetClientRect(s.vp,&mut r);if r.r>50&&r.b>50&&(pos.x<3||pos.y<3||pos.x>r.r-4||pos.y>r.b-4){let p=Pt{x:r.r/2,y:r.b/2};s.last=p;let mut scr=p;ClientToScreen(s.vp,&mut scr);SetCursorPos(scr.x,scr.y);}}},_=>{}}}
unsafe fn key(m:u32,w:usize,l:isize)->bool{if w>=256||(*S).modal{return false}let press=m==0x100||m==0x104;let first=l&(1<<30)==0;(*S).keys[w]=press;if press{fast();}
let ctrl=GetKeyState(0x11)<0;
if m!=0x104&&w==66&&!ctrl{if press&&first{stop_inputs();(*S).notice=None;if let Some(a)=(*S).app.as_mut(){a.toggle_game();}size();}return true}
if (*S).in_game(){if m!=0x104&&w==27{if press&&first{stop_inputs();if let Some(a)=(*S).app.as_mut(){a.quit_game();}size();}return true}
if m!=0x104&&w==32{if press&&first{if let Some(a)=(*S).app.as_mut(){a.game_flap();}(*S).repaint();}return true}
if m!=0x104&&!ctrl&&matches!(w,82|70|36|49|50|87|65|83|68|81|69|16){return true}}
if w==82{let s=&mut *S;if !s.in_game()&&s.pre.egg&&s.shown {if let Some(a)=&mut s.app{a.spray(press);}}return true}if !press||!first{return false}
if m==0x104{match w{32=>{let h=(*S).main;let mut p=Pt{x:0,y:(*S).u(35)};ClientToScreen(h,&mut p);context_menu(h,(p.x as u16 as isize)|((p.y as u16 as isize)<<16));},70=>popup(0),69=>popup(1),86=>popup(2),72=>popup(3),_=>return false}return true}
match w{79 if ctrl=>action(OPEN),67 if ctrl=>action(COPY),83 if ctrl&&GetKeyState(0x10)<0=>action(EXPORT),70|36=>action(RESET),49|27=>action(ORBIT),50=>action(FLY),71=>action(GRID),84=>action(TEXTURE),112=>action(HELP),121=>popup(0),_=>return false}true}
unsafe fn on_tick(){if S.is_null()||(*S).modal||IsIconic((*S).main)!=0{return}let s=&mut *S;let now=Instant::now();let dt=(now-s.timer).as_secs_f32().min(0.07);s.timer=now;if s.notice.as_ref().is_some_and(|x|now>=x.1){s.notice=None;s.repaint();}
if let Some(a)=s.app.as_mut(){if !a.game_active()&&(s.fly||s.mouse==2){let k=|n:usize|if s.keys[n]{1.0}else{0.0};let (f,r,u)=(k(87)-k(83),k(68)-k(65),k(69)-k(81));if f!=0.||r!=0.||u!=0.{a.fly(f,r,u,s.keys[16],dt*RATE[s.pre.speed]);}}let changed=a.tick();let seen=a.loaded();let rapid=a.game_active()||now<s.fast_until||a.loading()||s.keys[82]||s.mouse!=0||(s.fly&&[87,83,65,68,69,81].iter().any(|i|s.keys[*i]));let ms=if rapid{16}else{120};if s.interval!=ms{s.interval=ms;SetTimer(s.main,1,ms,0);}if !changed&&seen==s.shown&&!s.last_ui.is_empty() {let mut prior=s.last_ui.split('\n');if prior.next()==Some(a.title())&&prior.next()==Some(a.stats())&&prior.next()==Some(a.status())&&prior.next()==Some(if a.loading(){"true"}else{"false"}){return}}let hash=format!("{}\n{}\n{}\n{}{}",a.title(),a.stats(),a.status(),a.loading(),if a.game_active(){a.game_status()}else{String::new()});if hash!=s.last_ui {s.last_ui=hash;s.repaint();}if seen!=s.shown{s.shown=seen;ShowWindow(s.vp,if seen{5}else{0});if seen{SetFocus(s.vp);}size();}}}
unsafe fn workarea(mon:H)->Option<MonitorInfo>{let mut i:MonitorInfo=zeroed();i.size=std::mem::size_of::<MonitorInfo>()as u32;if mon!=0&&GetMonitorInfoW(mon,&mut i)!=0{Some(i)}else{None}}
fn chrome_hit(w:i32,h:i32,x:i32,y:i32,edge:i32,maximized:bool,bar:i32,menu_end:i32,buttons_start:i32)->isize{
if !maximized {let l=x<edge;let r=x>=w-edge;let t=y<edge;let b=y>=h-edge;
if t&&l{return 13}if t&&r{return 14}if b&&l{return 16}if b&&r{return 17}if t{return 12}if b{return 15}if l{return 10}if r{return 11}}
if y<bar&&x>=menu_end&&x<buttons_start{return 2}1
}
unsafe fn hit_window(h:H,l:isize)->isize{let s=&*S;let mut p=mouse_xy(l);ScreenToClient(h,&mut p);let mut rr=Rect::default();GetClientRect(h,&mut rr);let max=IsZoomed(h)!=0;
let dpi=(96.*s.sc).round()as u32;let edge=(GetSystemMetricsForDpi(32,dpi)+GetSystemMetricsForDpi(92,dpi)).max(s.u(5)).min(s.u(8));
chrome_hit(rr.r,rr.b,p.x,p.y,edge,max,s.u(35),s.u(MENU_X[4]),s.u(s.dims().0-138))}
unsafe fn context_menu(h:H,l:isize){if S.is_null()||(*S).modal{return}stop_inputs();let p=mouse_xy(l);let (command,_)=show_menu(-1,p);if command!=0{PostMessageW(h,0x112,command as usize,l);}}
fn make_fonts(sc:f32)->[H;5]{[font((11.*sc).round()as i32,600),font((14.*sc).round()as i32,400),font((14.*sc).round()as i32,600),font((19.*sc).round()as i32,600),font((23.*sc).round()as i32,600)]}
unsafe extern "system" fn wnd(h:H,m:u32,w:usize,l:isize)->isize{if S.is_null(){return DefWindowProcW(h,m,w,l)}let main=h==(*S).main;match m{
0x83 if main=>{if l!=0&&IsZoomed(h)!=0 {let r=&mut*(l as *mut Rect);if let Some(i)=workarea(MonitorFromRect(r,2)){*r=i.work;}}return 0},
0x84 if main=>{return hit_window(h,l)},
0x84 if h==(*S).vp&&(*S).in_game()=>{let hit=hit_window((*S).main,l);if (10..=17).contains(&hit){return -1}return 1},
0x85 if main=>return 0,
0x86 if main=>{(*S).repaint();return 1},
0xa0 if main=>{if (*S).hover!=0&&(*S).chrome_down==0{(*S).hover=0;(*S).repaint();}},
0xa5 if main&&w==2=>{context_menu(h,l);return 0},
0x2a3 if main=>{if (*S).chrome_down==0{(*S).hover=0;(*S).repaint();}return 0},
0x2e0 if main=>{let sc=((w&0xffff)as f32/96.).clamp(0.75,5.0);if (sc-(*S).sc).abs()>0.001{let next=make_fonts(sc);let old=std::mem::replace(&mut(*S).fonts,next);(*S).sc=sc;for f in old{DeleteObject(f);}}if l!=0{let r=&*(l as *const Rect);SetWindowPos(h,0,r.l,r.t,r.r-r.l,r.b-r.t,0x14);}size();return 0},
0x14=>return 1,
0xf=>{let mut ps:Paint=zeroed();let d=BeginPaint(h,&mut ps);if main{let(sx,sy)=((*S).w,(*S).h);if sx>0&&sy>0{let mem=CreateCompatibleDC(d);let bm=CreateCompatibleBitmap(d,sx,sy);if mem!=0&&bm!=0{let old=SelectObject(mem,bm);(*S).paint(mem);BitBlt(d,0,0,sx,sy,mem,0,0,0xCC0020);SelectObject(mem,old);}else{(*S).paint(d);}if bm!=0{DeleteObject(bm);}if mem!=0{DeleteDC(mem);}}}else if h==(*S).vp&&(*S).shown{if let Some(a)=(*S).app.as_mut(){a.render();}}EndPaint(h,&ps);return 0},
5 if main=>{if w!=1{size();}return 0},
0x24 if main=>{let p=&mut*(l as *mut Mmi);p.mintrack=Pt{x:(*S).u(500),y:(*S).u(465)};if let Some(i)=workarea(MonitorFromWindow(h,2)){p.maxpos=Pt{x:i.work.l-i.monitor.l,y:i.work.t-i.monitor.t};p.maxsize=Pt{x:i.work.r-i.work.l,y:i.work.b-i.work.t};}return 0},
0x113 if main=>{on_tick();return 0},
0x100|0x101|0x104|0x105=>{if key(m,w,l){return 0}},
0x200|0x201|0x202|0x204|0x205|0x207|0x208|0x20a=>{mouse(h,m,w,l);return 0},
0x233=>{let n=DragQueryFileW(w as H,0,null_mut(),0);if n>0&&n<32768{let mut p=vec![0u16;n as usize+1];let count=DragQueryFileW(w as H,0,p.as_mut_ptr(),p.len()as u32);if count>0{load(PathBuf::from(OsString::from_wide(&p[..count as usize])));}}DragFinish(w as H);return 0},
0x1c if w==0=>{(*S).chrome_down=0;(*S).hover=0;(*S).repaint();stop_inputs();if !(*S).fly{if let Some(a)=(*S).app.as_mut(){a.set_fly(false);}}return 0},0x215=>{(*S).chrome_down=0;(*S).repaint();(*S).mouse=0;if !(*S).fly{if let Some(a)=(*S).app.as_mut(){a.set_fly(false);}}return 0},


0x10 if main=>{KillTimer(h,1);(*S).app.take();DestroyWindow(h);return 0},
2 if main=>{KillTimer(h,1);(*S).app.take();PostQuitMessage(0);return 0},
_=>{}}DefWindowProcW(h,m,w,l)}
fn font(px:i32,weight:i32)->H{unsafe{CreateFontW(-px,0,0,0,weight,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr())}}
pub fn run(initial:Option<PathBuf>){unsafe{SetProcessDPIAware();let inst=GetModuleHandleW(null());let cl=wide("BroodanViewerShell1");let cv=wide("BroodanViewerCanvas1");let cp=wide(POP_CLASS);let arrow=LoadCursorW(0,32512usize as *const u16);
for (name,style,proc) in [(cl.as_ptr(),8u32,wnd as Proc),(cv.as_ptr(),0x20u32,wnd as Proc),(cp.as_ptr(),0x20000u32,menu_wnd as Proc)]{let wc=Cls{style,proc:Some(proc),e1:0,e2:0,inst,icon:LoadIconW(inst,1usize as *const u16),cursor:arrow,bg:0,menu:null(),name};if RegisterClassW(&wc)==0{MessageBoxW(0,wide("Не вдалося відкрити вікно переглядача.").as_ptr(),wide("Broodan Viewer").as_ptr(),16);return}}
let dc=GetDC(0);let sc=(GetDeviceCaps(dc,88)as f32/96.).clamp(1.,3.5);ReleaseDC(0,dc);let fonts=make_fonts(sc);
let h=CreateWindowExW(0,cl.as_ptr(),wide("Broodan Viewer").as_ptr(),0x02cf0000,i32::MIN,i32::MIN,(1060.*sc)as i32,(718.*sc)as i32,0,0,inst,null_mut());if h==0{for f in fonts{DeleteObject(f);}return}
let native_dpi=GetDpiForWindow(h);let actual_sc=if native_dpi>0{(native_dpi as f32/96.).clamp(0.75,5.)}else{sc};
let fonts=if (actual_sc-sc).abs()>0.001{for f in fonts{DeleteObject(f);}make_fonts(actual_sc)}else{fonts};let sc=actual_sc;
let mut state=Box::new(State{main:h,vp:0,app:None,pre:Pref::load(),sc,fonts,fly:false,mouse:0,last:Pt::default(),keys:[false;256],hover:0,timer:Instant::now(),fast_until:Instant::now(),interval:16,shown:false,last_ui:String::new(),notice:None,lastpath:None,modal:false,w:0,h:0,maximized:false,chrome_down:0});S=&mut *state;
// Keep WS_OVERLAPPEDWINDOW native sizing, system commands and maximize/restore,
// but recalculate its entire client frame after installing state.
SetWindowPos(h,0,0,0,0,0,0x37);
let v=CreateWindowExW(0,cv.as_ptr(),wide("").as_ptr(),0x44000000,0,0,1,1,h,0,inst,null_mut());(*S).vp=v;
if v==0{MessageBoxW(h,wide("Не вдалося створити область 3D.").as_ptr(),wide("Broodan Viewer").as_ptr(),16);DestroyWindow(h);}else{match App::new(v){Err(e)=>{MessageBoxW(h,wide(&e).as_ptr(),wide("Broodan Viewer").as_ptr(),16);DestroyWindow(h);},Ok(a)=>{(*S).app=Some(a);size();(*S).theme();DragAcceptFiles(h,1);DragAcceptFiles(v,1);ShowWindow(h,5);UpdateWindow(h);if let Some(p)=initial{load(p);}SetTimer(h,1,16,0);let mut msg:Msg=zeroed();while GetMessageW(&mut msg,0,0,0)>0{TranslateMessage(&msg);DispatchMessageW(&msg);}}}}
S=null_mut();for f in state.fonts{DeleteObject(f);}drop(state);}}

#[cfg(test)] mod chrome_tests { use super::*;
#[test]fn frame_hit_zones(){let hit=|x,y|maxless(x,y,false);assert_eq!(hit(1,1),13);assert_eq!(hit(998,1),14);assert_eq!(hit(1,598),16);assert_eq!(hit(998,598),17);assert_eq!(hit(1,300),10);assert_eq!(hit(998,300),11);assert_eq!(hit(350,1),12);assert_eq!(hit(350,599),15);assert_eq!(hit(350,17),2);assert_eq!(hit(100,17),1);assert_eq!(hit(950,17),1);assert_eq!(hit(350,40),1);assert_eq!(maxless(1,1,true),1);assert_eq!(maxless(350,1,true),2);assert_eq!(maxless(998,300,true),1);}
fn maxless(x:i32,y:i32,max:bool)->isize{chrome_hit(1000,600,x,y,7,max,35,276,862)}
#[test]fn menu_geometry_edge_and_dpi(){for scale in [1.,1.25,1.5,2.] {let a=menu_items(2);let b=submenu(91);let work=rc(-1280,-40,1280,1000);for pos in [Pt{x:100,y:40},Pt{x:1250,y:980},Pt{x:-1275,y:-30}]{let(union,main,child)=menu_geometry(&a,&b,pos,work,Some(7),scale);assert!(union.l>=work.l&&union.r<=work.r&&union.t>=work.t&&union.b<=work.b);let mainrow=rows(&a,main)[0].1;assert_eq!(menu_item_at(&a,main,mainrow.l+3,mainrow.t+3),Some(0));let childrow=rows(&b,child)[0].1;assert_eq!(menu_item_at(&b,child,childrow.l+3,childrow.t+3),Some(0));assert_eq!(menu_item_at(&a,main,main.l-1,main.t+1),None);}}}
#[test]fn matching_frame_insets(){for sc in [1.,1.25,1.5,1.75,2.5]{for (w,h) in [(1060,660),(701,609),(533,461),(1589,1007)]{let s=State{main:0,vp:0,app:None,pre:Pref::default(),sc,fonts:[0;5],fly:false,mouse:0,last:Pt::default(),keys:[false;256],hover:0,timer:Instant::now(),fast_until:Instant::now(),interval:16,shown:false,last_ui:String::new(),notice:None,lastpath:None,modal:false,w,h,maximized:false,chrome_down:0};let f=s.content_px();let m=s.model_px();assert_eq!(w-f.r,h-f.b);assert_eq!(w-m.r,h-m.b);assert_eq!(m.b-f.b,m.r-f.r);let g=s.game_px();assert_eq!(g,f);assert_eq!(g.t,s.u(35));assert!(w-f.r>0);}}}
#[test]fn warm_default_palette(){let p=Pref::default();let c=p.palette();assert_eq!(c.root,0x1d1c1b);assert_eq!(c.hot,0x302e2b);assert_eq!(p.background(),0x1b1a19);assert!((c.acc>>16)&255 > 200);}
}
