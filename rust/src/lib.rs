use godot::prelude::*;

mod shadow_viewport;
mod portal;
mod ball;
mod player_ball;
mod remote_copy;
mod vision_occluder;
mod utils;
mod resolution_manager;
mod solid_wall;
mod mobile;
mod settings;
mod autoload;
mod map;
mod overlay_container;
mod main_view;
mod main_control;


struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}
