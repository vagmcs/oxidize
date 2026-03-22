#![allow(non_snake_case)]

mod components;
mod mock;
mod pages;

use pages::home::App;

fn main() {
    dioxus::launch(App);
}
