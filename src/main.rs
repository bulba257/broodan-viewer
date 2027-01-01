#![cfg_attr(windows, windows_subsystem="windows")]
#[cfg(windows)] mod app;
#[cfg(windows)] mod gl;
#[cfg(windows)] mod ui;
mod camera;
mod game;
mod game_shape;
#[cfg(windows)]
fn main(){ui::run(std::env::args_os().nth(1).map(std::path::PathBuf::from));}
#[cfg(not(windows))] fn main(){eprintln!("Broodan Viewer is a native Windows desktop app.");}
