
use godot::classes::input::MouseMode;
use godot::prelude::*;
use godot::classes::{ INode, Input, DisplayServer, Timer  };
use crate::resolution_manager::ResolutionManaterR;
use crate::{ settings::SettingsManagerR  };
use godot::classes::display_server::WindowMode;


// This does not do anything on its own.
// It just calls the singletons, which exist outside of the scene tree, once to initialize them.
// And also passes some signals to/from the scene tree


#[derive(GodotClass)]
#[class(  base=Node)]
pub struct Autoload {
    old_mode : WindowMode, // Window mode that was used before switching to fullscreen
    prev_mouse_pos : Vector2,
    mouse_hide_timer : Gd<Timer>,
    base: Base<Node>
}

#[godot_api]
impl INode for Autoload {

    fn init( base: Base<Node>) ->Self {
        Self {
            old_mode : WindowMode::WINDOWED,
            prev_mouse_pos : Vector2::ZERO,
            mouse_hide_timer : Timer::new_alloc(),
            base,
        }
    }

    fn ready(&mut self) {

        // Initializes all singletons
        // The scene tree may not be ready yet. So a reference to this node is passed to the singletons to be used as a safe place to touch.

        godot_print!( "Initializing singletons" );
        SettingsManagerR::singleton().bind_mut().initialize( self.to_gd() );
        ResolutionManaterR::singleton().bind_mut().initialize( self.to_gd() );

        self.mouse_hide_timer.signals().timeout().connect_other( &self.to_gd(), Self::hide_mouse );
        self.mouse_hide_timer.set_wait_time( 2.0 );
        self.mouse_hide_timer.set_one_shot(true);
        let t = self.mouse_hide_timer.clone();
        self.base_mut().add_child(&t);

        self.base().get_tree().get_root().unwrap().signals().size_changed().connect_other( &self.to_gd(), Self::window_size_changed );
        self.window_size_changed()
    }

    fn process( &mut self, _delta : f32 ){
        if Input::singleton().is_action_just_pressed("exit") {
            self.base().get_tree().quit();
        }

        // Handle fullscreen
        if Input::singleton().is_action_just_pressed("maximize") {
            if DisplayServer::singleton().window_get_mode() == WindowMode::EXCLUSIVE_FULLSCREEN {
                DisplayServer::singleton().window_set_mode( self.old_mode );
            } else {
                self.old_mode = DisplayServer::singleton().window_get_mode();
                DisplayServer::singleton().window_set_mode( WindowMode::EXCLUSIVE_FULLSCREEN );
            }
        }

        // Handle mouse hiding
        let mouse_pos : Vector2 =  self.base().get_viewport().unwrap().get_mouse_position();
        if !( mouse_pos - self.prev_mouse_pos ).is_zero_approx() {
            self.prev_mouse_pos = mouse_pos;
            self.mouse_hide_timer.start();
            Input::singleton().set_mouse_mode( MouseMode::VISIBLE );
        }
    }


}


impl Autoload {

    fn window_size_changed( &mut self) {
        let res = self.base().get_tree().get_root().unwrap().get_size();
        ResolutionManaterR::singleton().bind_mut().display_resolution = res;

    }

    fn hide_mouse( &mut self) {
        Input::singleton().set_mouse_mode( MouseMode::HIDDEN );
    }
}
