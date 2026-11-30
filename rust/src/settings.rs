

use godot::classes::{DisplayServer, Engine, Window};
use godot::classes::viewport::{DefaultCanvasItemTextureFilter, Msaa};
use godot::prelude::*;
use godot::global::Error;
use godot::classes::{ ConfigFile, IObject, Timer, display_server::WindowMode, InputMap, InputEvent };
use crate::{ autoload::Autoload  };
use godot::builtin::Dictionary;

const USER_CONFIG_PATH : &str = "user://settings.cfg";
const KEYBIND_PATH : &str = "user://keybinds.cfg";


#[derive(GodotClass)]
#[class( singleton, base=Object)]
pub struct SettingsManagerR {
    configuration : Config,
    keybind_config : Gd<ConfigFile>,
    save_timer : Gd<Timer>,
    apply_timer : Gd<Timer>,
    base: Base<Object>,
}

#[godot_api]
impl IObject for SettingsManagerR {

    fn init( base: Base<Object>) ->Self {
        Self {
            configuration : Config::default(),
            keybind_config : ConfigFile::new_gd(),
            save_timer : Timer::new_alloc(),
            apply_timer : Timer::new_alloc(),
            base,
        }
    }
}


#[godot_api]
impl SettingsManagerR {

    #[signal]
    pub fn graphics_settings_changed();

    pub fn initialize( &mut self, mut safe_node : Gd<Autoload> ){

        self.save_timer.set_one_shot( true );
        self.save_timer.signals().timeout().connect_other( &self.to_gd(), Self::save_to_file );
        safe_node.add_child( &self.save_timer );

        self.apply_timer.set_one_shot( true );
        self.apply_timer.signals().timeout().connect_other( &self.to_gd(), Self::apply_physics_fps );
        safe_node.add_child( &self.apply_timer );


        self.load_keybinds( KEYBIND_PATH );
        self.load_from_file( USER_CONFIG_PATH );



        let root = safe_node.get_tree().get_root().unwrap();

        root.signals().size_changed().connect_other( self, Self::on_window_resized );
        self.apply_timer.set_wait_time( 2.0 );
        self.apply_timer.start();
    }


    // Tell gdscript what our current config is
    #[func]
    fn get_config(&self) -> Dictionary<Variant, Variant> {
        self.configuration.to_dictionary()
    }

    // Take new config from gdscript
    #[func]
    fn set_config(&mut self, dict: Dictionary<Variant, Variant>) {
        self.configuration = Config::from_dictionary(&dict);
        self.apply_config();
    }




    fn set_window_size( &self, new_size : Vector2i ) {
        let tree = Engine::singleton().get_main_loop().unwrap().cast::<SceneTree>();
        tree.get_root().unwrap().set_size( new_size );
    }

    fn _get_root() -> Gd<Window> {
        let tree = Engine::singleton().get_main_loop().unwrap().cast::<SceneTree>();
        let root = tree.get_root().unwrap();
        return root;
    }

    #[func]
    fn apply_config( &mut self ){
        // Set window size
        DisplayServer::singleton().window_set_mode( self.configuration.window_mode );
        if self.configuration.window_mode == WindowMode::WINDOWED {
            self.set_window_size( self.configuration.window_size );
        }

        self.apply_physics_fps();
        self.signals().graphics_settings_changed().emit();

    }

    fn apply_physics_fps( &mut self ){
        Engine::singleton().set_physics_ticks_per_second( self.get_physics_fps() );
    }

    fn load_from_file( &mut self, path : &str ) {
        let mut user_config : Gd<ConfigFile> = ConfigFile::new_gd();
        let err = user_config.load( path );

        if err != Error::OK {
            // The file may not exist so this is fine.
            godot_warn!("Failed to load user config: {:?}", err);
            return;
        }

        if user_config.has_section_key( "video", "msaa" ) {
            match user_config.get_value( "video", "msaa" ).try_to::<Msaa>() {
                Ok(v) => self.configuration.msaa=v,
                Err(e) => godot_warn!( "Invalid msaa value in config: {:?}", e ),
            }
        };

        if user_config.has_section_key( "video", "texture_filtering" ) {
            match user_config.get_value( "video", "texture_filtering" ).try_to::<DefaultCanvasItemTextureFilter>() {
                Ok(v) => self.configuration.texture_filtering=v,
                Err(e) => godot_warn!( "Invalid texture_filtering value in config: {:?}", e ),
            }
        };

        if user_config.has_section_key( "video", "window_mode" ) {
            match user_config.get_value( "video", "window_mode" ).try_to::<WindowMode>() {
                Ok(v) => self.configuration.window_mode=v,
                Err(e) => godot_warn!( "Invalid window_mode value in config: {:?}", e ),
            }
        };

        if user_config.has_section_key( "video", "internal_resolution" ) {
            match user_config.get_value( "video", "internal_resolution" ).try_to::<Vector2i>() {
                Ok(v) => self.configuration.internal_resolution=v,
                Err(e) => godot_warn!( "Invalid internal_resolution value in config: {:?}", e ),
            }
        };

        if user_config.has_section_key( "video", "window_size" ) {
            match user_config.get_value( "video", "window_size" ).try_to::<Vector2i>() {
                Ok(v) => self.configuration.window_size=v,
                Err(e) => godot_warn!( "Invalid window_size value in config: {:?}", e ),
            }
        };

        if user_config.has_section_key( "video", "resolution_flex" ) {
            match user_config.get_value( "video", "resolution_flex" ).try_to::<Vector2>() {
                Ok(v) => self.configuration.resolution_flex=v,
                Err(e) => godot_warn!( "Invalid resolution_flex value in config: {:?}", e ),
            }
        };

        if user_config.has_section_key( "video", "fractional_scaling" ) {
            match user_config.get_value( "video", "fractional_scaling" ).try_to::<bool>() {
                Ok(v) => self.configuration.fractional_scaling=v,
                Err(e) => godot_warn!( "Invalid fractional_scaling value in config: {:?}", e ),
            }
        };

        if user_config.has_section_key( "video", "physics_fps" ) {
            match user_config.get_value( "video", "physics_fps" ).try_to::<i32>() {
                Ok(v) => self.configuration.physics_fps=v,
                Err(e) => godot_warn!( "Invalid physics_fps value in config: {:?}", e ),
            }
        };


        self.apply_config();

    }

    fn load_keybinds( &mut self, path : &str){
        let err = self.keybind_config.load( path );
        if err != Error::OK {
            // The file may not exist so this is fine.
            godot_warn!("Failed to load user key config: {:?}", err);
            return;
        } else {
            let mut input_map = InputMap::singleton();
            for action in input_map.get_actions().iter_shared() {
                Self::load_keybind( &self.keybind_config, &mut input_map, action.to_string().as_str() );
            }
        }
    }

    fn load_keybind( config: &Gd<ConfigFile>, input_map: &mut Gd<InputMap>, action: &str ) {
        if !config.has_section_key("keys", action) {
            return;
        }

        let value = config.get_value("keys", action);

        match value.try_to::<Gd<InputEvent>>() {
            Ok(event) => {
                input_map.action_erase_events(action);
                input_map.action_add_event(action, &event);
            }
            Err(e) => {
                godot_warn!("Failed to load keybind '{}': {:?}", action, e);
            }
        }
    }

    #[func]
    fn set_keybind( &mut self, action: GString, key : Gd<InputEvent> ) {
        let action_name = StringName::from(&action);
        let mut input_map = InputMap::singleton();

        input_map.action_erase_events( &action_name);
        input_map.action_add_event( &action_name, &key);

        self.keybind_config.set_value(
            "keys",
            &action,
            &key.to_variant(),
        );

        self.keybind_config.save( KEYBIND_PATH );
    }



    fn save_to_file( &mut self ) {
        let mut config = ConfigFile::new_gd();
        config.set_value( "video", "msaa", &self.configuration.msaa.to_variant() );
        config.set_value( "video", "texture_filtering", &self.configuration.texture_filtering.to_variant() );
        config.set_value( "video", "window_mode", &self.configuration.window_mode.to_variant() );
        config.set_value( "video", "internal_resolution", &self.configuration.internal_resolution.to_variant() );
        config.set_value( "video", "window_size", &self.configuration.window_size.to_variant() );
        config.set_value( "video", "resolution_flex", &self.configuration.resolution_flex.to_variant() );
        config.set_value( "video", "fractional_scaling", &self.configuration.fractional_scaling.to_variant() );
        config.set_value( "video", "physics_fps", &self.configuration.physics_fps.to_variant() );
        config.set_value( "video", "physics_fps", &self.configuration.physics_fps.to_variant() );

        config.save( USER_CONFIG_PATH );
    }

    fn on_window_resized( &mut self ){
        if DisplayServer::singleton().window_get_mode() == WindowMode::MINIMIZED {
            return;
        }

        self.configuration.window_mode = DisplayServer::singleton().window_get_mode();

        if DisplayServer::singleton().window_get_mode() == WindowMode::WINDOWED {
            self.configuration.window_size = DisplayServer::singleton().window_get_size();
        }

        self.save_timer.start();
    }

    #[func]
    pub fn get_internal_resolution(&self) ->Vector2i {
        return self.configuration.internal_resolution;
    }

    #[func]
    pub fn get_window_mode(&self) ->WindowMode {
        return self.configuration.window_mode;
    }

    #[func]
    pub fn get_window_size(&self) ->Vector2i {
        return self.configuration.window_size;
    }

    #[func]
    pub fn get_resolution_flex( &self ) ->Vector2 {
        return self.configuration.resolution_flex;
    }

    #[func]
    pub fn get_fractional_scaling( &self ) ->bool {
        return self.configuration.fractional_scaling;
    }

    #[func]
    pub fn get_msaa( &self ) ->Msaa {
        return self.configuration.msaa;
    }

    #[func]
    pub fn get_texture_filtering( &self ) ->DefaultCanvasItemTextureFilter {
        return self.configuration.texture_filtering;
    }

    #[func]
    fn get_physics_fps( &mut self ) ->i32 {
        if self.configuration.physics_fps > 0 {
            return self.configuration.physics_fps;
        } else {
            godot_print!( "Targeting {} fps", self.configuration.display_hz );
            return self.configuration.display_hz;
        }
    }



}





struct Config {
    // Screen refresh rate.
    display_hz : i32,
    msaa : Msaa,
    texture_filtering : DefaultCanvasItemTextureFilter,
    window_mode : WindowMode,
    internal_resolution : Vector2i,
    window_size : Vector2i,
    resolution_flex : Vector2,
    fractional_scaling : bool,
    physics_fps : i32,

}



impl Default for Config {
    fn default() -> Config {
        Config {
            display_hz : 60,
            msaa : Msaa::MSAA_2X,
            texture_filtering : DefaultCanvasItemTextureFilter::LINEAR,
            window_mode : WindowMode::WINDOWED,
            internal_resolution : Vector2i { x: 1280, y: 720 },
            window_size : Vector2i { x: 1280, y: 720 },
            resolution_flex : Vector2 { x: 1.1, y: 2.0 },
            fractional_scaling : false,
            physics_fps : 0,
        }
    }
}

impl Config {
    pub fn to_dictionary(&self) -> Dictionary<Variant, Variant> {
        let mut dict = Dictionary::new();

        dict.set("display_hz", self.display_hz);
        dict.set("msaa", self.msaa);
        dict.set("texture_filtering", self.texture_filtering);
        dict.set("window_mode", self.window_mode);
        dict.set("internal_resolution", self.internal_resolution);
        dict.set("window_size", self.window_size);
        dict.set("resolution_flex", self.resolution_flex);
        dict.set("fractional_scaling", self.fractional_scaling);
        dict.set("physics_fps", self.physics_fps);

        dict
    }

    pub fn from_dictionary(dict: &Dictionary<Variant, Variant>) -> Self {
        Self {
            display_hz: dict.get("display_hz").expect("Invalid display_hz").to(),
            msaa: dict.get("msaa").expect("Invalid msaa").to(),
            texture_filtering: dict.get("texture_filtering").expect("Invalid texture_filtering").to(),
            window_mode: dict.get("window_mode").expect("Invalid window_mode").to(),
            internal_resolution: dict.get("internal_resolution").expect("Invalid internal_resolution").to(),
            window_size: dict.get("window_size").expect("Invalid window_size").to(),
            resolution_flex: dict.get("resolution_flex").expect("Invalid resolution_flex").to(),
            fractional_scaling: dict.get("fractional_scaling").expect("Invalid fractional_scaling").to(),
            physics_fps: dict.get("physics_fps").expect("Invalid physics_fps").to(),
        }
    }
}
