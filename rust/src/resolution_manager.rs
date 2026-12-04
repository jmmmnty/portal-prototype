use godot::prelude::*;
use godot::classes::Timer;
use crate::settings::SettingsManagerR;
use crate::{utils};
use crate::{ autoload::Autoload  };


#[derive(GodotClass)]
#[class( singleton, base=Object)]
pub struct ResolutionManaterR {
    // Internal resolution determines view distance
    pub display_resolution : Vector2i,
    #[var]
    pub internal_resolution : Vector2i,

    // Viewport resolution includes integer scaling
    #[var]
    pub viewport_resolution : Vector2i,

    #[var]
    pub multiplier : i32,

    #[var]
    pub scale : f32,

    // Offset to keep view centered with black bars
    #[var]
    pub vieweport_offset : Vector2i,

    // Polygon that covers the viewport
    #[var]
    pub viewport_polygon : PackedVector2Array,


    fractional_scaling : bool,

    target_resolution : Vector2i,
    // 720p  Vector2(1280, 720)
    // 1080p Vector2(1920, 1080)
    // 1440p Vector2(2560, 1440)

    // Allow drawing this multiplier bigger area to avoid black bars
    extend_limit : Vector2,

    // Avoid resizing constantly when dragging
    timer : Gd<Timer>,

    base: Base<Object>

}

#[godot_api]
impl IObject for ResolutionManaterR {

    fn init( base: Base<Object>) ->Self {
        Self {
            display_resolution : Vector2i::ONE,
            internal_resolution : Vector2i::ZERO,
            viewport_resolution : Vector2i::ZERO,
            target_resolution : Vector2i { x: 800, y: 480 },
            vieweport_offset : Vector2i::ZERO,
            viewport_polygon : PackedVector2Array::new(),
            fractional_scaling : false,
            extend_limit : Vector2::ONE,
            multiplier : 1,
            scale : 1.0,
            timer : Timer::new_alloc(),
            base,
        }
    }

}

#[godot_api]
impl ResolutionManaterR {

    pub fn initialize( &mut self, mut safe_node : Gd<Autoload> ){

        self.timer.set_one_shot( true );
        self.timer.signals().timeout().connect_other( &self.to_gd(), Self::set_to_display2 );
        safe_node.add_child( &self.timer );

        let get_root = safe_node.get_tree().get_root();
        get_root.signals().size_changed().connect_other( &self.to_gd(), Self::delayed_set_size );
        SettingsManagerR::singleton().signals().graphics_settings_changed().connect_other(  &self.to_gd(), Self::on_settings_changed );

        self.display_resolution = safe_node.get_tree().get_root().get_size();

        self.set_to_display2( );


    }

    fn on_settings_changed( &mut self) {
        self.target_resolution = SettingsManagerR::singleton().bind().get_internal_resolution();
        self.extend_limit = SettingsManagerR::singleton().bind().get_resolution_flex();
        self.fractional_scaling = SettingsManagerR::singleton().bind().get_fractional_scaling();
        self.set_to_display2( );
    }

    #[signal]
    pub fn resolution_changed();

    fn delayed_set_size( &mut self ){
        self.timer.set_wait_time( 0.02);
        self.timer.start();

    }

    fn set_to_display2( &mut self  ){

        if self.fractional_scaling{
            let x : i32 = self.display_resolution.x / self.target_resolution.x;
            let y : i32 = self.display_resolution.y / self.target_resolution.y;
            self.multiplier = i32::min( x, y );
            self.multiplier = i32::max( self.multiplier, 1 );

            let x : f32 = self.display_resolution.x as f32 / self.target_resolution.x as f32;
            let y : f32 = self.display_resolution.y as f32 / self.target_resolution.y as f32;
            self.scale = f32::min( x, y ) / self.multiplier as f32
        } else {
            self.scale = 1.0;

            let x : f32 = self.display_resolution.x as f32 / self.target_resolution.x as f32;
            let y : f32 = self.display_resolution.y as f32 / self.target_resolution.y as f32;

            self.multiplier = i32::max( f32::round( f32::min( x, y ) ) as i32, 1 )
        }


        let x1 : i32 = ( self.target_resolution.x as f32 * self.extend_limit.x ) as i32;
        let x2 : i32 = ( self.display_resolution.x as f32 / self.multiplier as f32 / self.scale ) as i32;

        let y1 : i32 = ( self.target_resolution.y as f32 * self.extend_limit.y ) as i32;
        let y2 : i32 = ( self.display_resolution.y as f32 / self.multiplier as f32 / self.scale ) as i32;

        self.internal_resolution.x = i32::min( x1, x2 );
        self.internal_resolution.y = i32::min( y1, y2 );

        // Internal resolution must be even number to avoid rounding errors
        self.internal_resolution.x += self.internal_resolution.x % 2;
        self.internal_resolution.y += self.internal_resolution.y % 2;

        self.viewport_resolution = self.internal_resolution * self.multiplier;

        self.vieweport_offset = ( self.display_resolution - ( self.viewport_resolution.to_vector2() * self.scale ).to_vector2i() ) / 2;

        self.viewport_polygon = utils::centered_rect_polygon( &self.internal_resolution.to_vector2() );

        let multiplier : i32 = self.multiplier;
        let scale : f32 = self.scale;
        let internal = ( self.internal_resolution.x, self.internal_resolution.y );
        let viewport = ( self.viewport_resolution.x, self.viewport_resolution.y );
        let offset = self.vieweport_offset;
        godot_print!( "Window - multiplier: {multiplier}, scale: {scale}, internal: {internal:?}, external: {viewport:?}, offset: {offset:?}" );

        self.signals().resolution_changed().emit();
    }
}
