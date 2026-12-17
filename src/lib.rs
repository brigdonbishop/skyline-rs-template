#![feature(
    proc_macro_hygiene
)]
#![allow(
    unused_macros
)]

mod mario;
mod custom;
mod zelda;

#[skyline::main(name = "smashline_test")]
pub fn main() {
    mario::install();
    zelda::install();
}
