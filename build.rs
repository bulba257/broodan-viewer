use std::{env,process::Command};
fn main(){
 for file in ["res/app.rc","res/app.ico","res/app.manifest","res/notices.zip"] {println!("cargo:rerun-if-changed={file}");}
 if env::var("TARGET").unwrap()=="x86_64-pc-windows-gnu"{
 let out=std::path::PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("appres.o");
 let status=Command::new("x86_64-w64-mingw32-windres").args(["-Ires","-i","res/app.rc","-O","coff","-o"]).arg(&out).status().expect("Windows resource compiler required");
 assert!(status.success(),"resource compilation failed"); println!("cargo:rustc-link-arg={}",out.display()); }
}
