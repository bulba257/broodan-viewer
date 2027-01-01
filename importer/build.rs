// Standalone C parsers, linked into the executable. No importer DLLs.
use std::process::Command;
use std::path::PathBuf;
use std::env;
fn run(c:&mut Command) { let status=c.status().expect("missing native compiler or archiver"); assert!(status.success(),"failed: {:?}",c); }
fn main() {
 let target=env::var("TARGET").unwrap(); let host=env::var("HOST").unwrap();
 let msvc=target.ends_with("msvc"); let mingw=target.ends_with("windows-gnu")&&host!=target;
 fn tool(kind:&str,target:&str,default:&str)->String { env::var(format!("{}_{}",kind,target)).or_else(|_|env::var(format!("{}_{}",kind,target.replace("-","_")))).or_else(|_|env::var(kind)).unwrap_or(default.into()) }
 let cc=tool("CC",&target,if msvc{"cl"}else if mingw{"x86_64-w64-mingw32-gcc"}else{"cc"});
 let ar=tool("AR",&target,if msvc{"lib"}else if mingw{"x86_64-w64-mingw32-ar"}else{"ar"}); let out=PathBuf::from(env::var_os("OUT_DIR").unwrap()); let mut objs=Vec::new();
 for (file,stem) in [("vendor/ufbx.c","ufbx"),("src/native.c","native")] {
 let obj=out.join(format!("{stem}.{}",if msvc{"obj"}else{"o"})); let mut c=Command::new(&cc);
 if msvc {c.args(["/nologo","/O1","/MT","/std:c11","/w","/Ivendor","/c",file]).arg(format!("/Fo{}",obj.display()));}else{c.args(["-std=c11","-Os","-fno-strict-aliasing","-ffunction-sections","-fdata-sections","-Ivendor","-c",file,"-o"]).arg(&obj);}
 run(&mut c); objs.push(obj);}
 let mut c=Command::new(ar);if msvc {c.arg("/nologo").arg(format!("/OUT:{}",out.join("brudan_parser.lib").display()));}else{c.arg("crs").arg(out.join("libbrudan_parser.a"));}run(c.args(objs));
 println!("cargo:rustc-link-search=native={}",out.display());println!("cargo:rustc-link-lib=static=brudan_parser"); if !target.contains("windows"){println!("cargo:rustc-link-lib=m");} println!("cargo:rerun-if-changed=vendor");println!("cargo:rerun-if-changed=src/native.c");println!("cargo:rerun-if-changed=src/gltf.inc");
}
