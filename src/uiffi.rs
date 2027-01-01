#![allow(non_snake_case,dead_code)]
use std::ffi::c_void;
pub type H=isize;
#[repr(C)] #[derive(Copy,Clone,Default,Debug,PartialEq)] pub struct Rect {pub l:i32,pub t:i32,pub r:i32,pub b:i32}
#[repr(C)] #[derive(Copy,Clone,Default)] pub struct Pt {pub x:i32,pub y:i32}
pub type Proc=unsafe extern "system" fn(H,u32,usize,isize)->isize;
#[repr(C)] pub struct Cls {pub style:u32,pub proc:Option<Proc>,pub e1:i32,pub e2:i32,pub inst:H,pub icon:H,pub cursor:H,pub bg:H,pub menu:*const u16,pub name:*const u16}
#[repr(C)] pub struct Msg {pub hwnd:H,pub msg:u32,pub wp:usize,pub lp:isize,pub time:u32,pub pt:Pt,pub private:u32}
#[repr(C)] pub struct Paint {pub dc:H,pub erase:i32,pub rect:Rect,pub restore:i32,pub inc:i32,pub pad:[u8;32]}
#[repr(C)] pub struct Ofn {pub size:u32,pub hwnd:H,pub inst:H,pub filter:*const u16,pub custom:*mut u16,pub maxcust:u32,pub index:u32,pub file:*mut u16,pub maxfile:u32,pub title:*mut u16,pub maxtitle:u32,pub dir:*const u16,pub caption:*const u16,pub flags:u32,pub offset:u16,pub extoff:u16,pub defext:*const u16,pub data:isize,pub hook:usize,pub templ:*const u16,pub res:*mut c_void,pub dres:u32,pub flagsex:u32}
#[repr(C)] pub struct Mmi {pub reserved:Pt,pub maxsize:Pt,pub maxpos:Pt,pub mintrack:Pt,pub maxtrack:Pt}
#[repr(C)] pub struct Dib {pub ty:u32,pub id:u32,pub item:u32,pub action:u32,pub state:u32,pub hwnd:H,pub dc:H,pub rect:Rect,pub data:usize}
#[repr(C)] pub struct Mib {pub ty:u32,pub id:u32,pub item:u32,pub width:u32,pub height:u32,pub data:usize}
#[link(name="user32")] extern "system"{
pub fn RegisterClassW(c:*const Cls)->u16; pub fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,inst:H,param:*mut c_void)->H;pub fn DefWindowProcW(h:H,m:u32,w:usize,l:isize)->isize;pub fn PostQuitMessage(code:i32);pub fn DestroyWindow(h:H)->i32;pub fn ShowWindow(h:H,n:i32)->i32;pub fn UpdateWindow(h:H)->i32;pub fn MoveWindow(h:H,x:i32,y:i32,w:i32,hh:i32,rep:i32)->i32;pub fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32;pub fn TranslateMessage(m:*const Msg)->i32;pub fn DispatchMessageW(m:*const Msg)->isize;pub fn SetTimer(h:H,id:usize,ms:u32,cb:usize)->usize;pub fn KillTimer(h:H,id:usize)->i32;pub fn LoadCursorW(h:H,id:*const u16)->H;pub fn LoadIconW(h:H,id:*const u16)->H;pub fn BeginPaint(h:H,p:*mut Paint)->H;pub fn EndPaint(h:H,p:*const Paint)->i32;pub fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32;pub fn FillRect(h:H,r:*const Rect,b:H)->i32;pub fn DrawTextW(dc:H,s:*const u16,n:i32,r:*mut Rect,flags:u32)->i32;pub fn GetClientRect(h:H,r:*mut Rect)->i32;pub fn SetCapture(h:H)->H;pub fn ReleaseCapture()->i32;pub fn GetCapture()->H;pub fn SetFocus(h:H)->H;pub fn GetKeyState(k:i32)->i16;pub fn ClientToScreen(h:H,p:*mut Pt)->i32;pub fn ScreenToClient(h:H,p:*mut Pt)->i32;pub fn GetCursorPos(p:*mut Pt)->i32;pub fn SetCursorPos(x:i32,y:i32)->i32;pub fn MessageBoxW(h:H,text:*const u16,cap:*const u16,typ:u32)->i32;pub fn SetProcessDPIAware()->i32;pub fn GetDC(h:H)->H;pub fn ReleaseDC(h:H,dc:H)->i32;pub fn CreatePopupMenu()->H;pub fn AppendMenuW(h:H,flags:u32,id:usize,s:*const u16)->i32;pub fn TrackPopupMenu(h:H,flags:u32,x:i32,y:i32,res:i32,owner:H,r:*const Rect)->i32;pub fn DestroyMenu(h:H)->i32;pub fn SetWindowTextW(h:H,s:*const u16)->i32;pub fn OpenClipboard(h:H)->i32;pub fn CloseClipboard()->i32;pub fn EmptyClipboard()->i32;pub fn SetClipboardData(fmt:u32,h:H)->H;
}
#[link(name="gdi32")] extern "system" {
pub fn CreateSolidBrush(c:u32)->H;pub fn CreatePen(style:i32,w:i32,c:u32)->H;pub fn SelectObject(dc:H,o:H)->H;pub fn DeleteObject(o:H)->i32;pub fn GetStockObject(i:i32)->H;pub fn RoundRect(dc:H,l:i32,t:i32,r:i32,b:i32,ew:i32,eh:i32)->i32;pub fn Ellipse(dc:H,l:i32,t:i32,r:i32,b:i32)->i32;pub fn MoveToEx(dc:H,x:i32,y:i32,p:*mut Pt)->i32;pub fn LineTo(dc:H,x:i32,y:i32)->i32;pub fn SetBkMode(dc:H,mode:i32)->i32;pub fn SetTextColor(dc:H,c:u32)->u32;pub fn CreateFontW(h:i32,w:i32,esc:i32,orient:i32,weight:i32,ital:u32,under:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,ff:u32,name:*const u16)->H;pub fn CreateCompatibleDC(dc:H)->H;pub fn CreateCompatibleBitmap(dc:H,w:i32,h:i32)->H;pub fn DeleteDC(dc:H)->i32;pub fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,op:u32)->i32;pub fn GetDeviceCaps(dc:H,index:i32)->i32;
}
#[link(name="shell32")] extern "system" {pub fn DragAcceptFiles(h:H,v:i32);pub fn DragQueryFileW(h:H,idx:u32,out:*mut u16,len:u32)->u32;pub fn DragFinish(h:H);}
#[link(name="comdlg32")] extern "system" {pub fn GetOpenFileNameW(o:*mut Ofn)->i32;pub fn GetSaveFileNameW(o:*mut Ofn)->i32;}
#[link(name="kernel32")] extern "system" {pub fn GetModuleHandleW(n:*const u16)->H;pub fn GlobalAlloc(flags:u32,n:usize)->H;pub fn GlobalLock(h:H)->*mut c_void;pub fn GlobalUnlock(h:H)->i32;pub fn GlobalFree(h:H)->H;}
#[link(name="dwmapi")] extern "system" {pub fn DwmSetWindowAttribute(h:H,a:u32,val:*const c_void,len:u32)->i32;}
#[repr(C)]pub struct MonitorInfo{pub size:u32,pub monitor:Rect,pub work:Rect,pub flags:u32}
#[repr(C)]pub struct Track{pub size:u32,pub flags:u32,pub hwnd:H,pub hover:u32}
#[link(name="user32")] extern "system"{
pub fn IsZoomed(h:H)->i32;pub fn IsIconic(h:H)->i32;pub fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,hgt:i32,flags:u32)->i32;pub fn MonitorFromWindow(h:H,flags:u32)->H;pub fn MonitorFromRect(r:*const Rect,flags:u32)->H;pub fn GetMonitorInfoW(h:H,info:*mut MonitorInfo)->i32;pub fn GetWindowRect(h:H,r:*mut Rect)->i32;pub fn GetSystemMenu(h:H,revert:i32)->H;pub fn PostMessageW(h:H,m:u32,w:usize,l:isize)->i32;pub fn TrackMouseEvent(t:*mut Track)->i32;pub fn GetSystemMetricsForDpi(index:i32,dpi:u32)->i32;pub fn GetDpiForWindow(h:H)->u32;
}

#[link(name="user32")] extern "system" {pub fn GetFocus()->H;pub fn SetWindowRgn(h:H,rgn:H,repaint:i32)->i32;}
#[link(name="gdi32")] extern "system" {pub fn CreateRoundRectRgn(l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->H;pub fn CombineRgn(d:H,s1:H,s2:H,mode:i32)->i32;}
