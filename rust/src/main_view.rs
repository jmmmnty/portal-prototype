use godot::prelude::*;
use godot::classes::{ ISubViewportContainer, SubViewportContainer };
use crate::resolution_manager::ResolutionManaterR;

#[derive(GodotClass)]
#[class( init, base=SubViewportContainer)]
struct MainView {
    base: Base<SubViewportContainer>
}

#[godot_api]
impl ISubViewportContainer for MainView {

    fn ready( &mut self ){
        self.base_mut().set_stretch(true);
        ResolutionManaterR::singleton().signals().resolution_changed().connect_other( &self.to_gd(), Self::set_view_size2 );
        self.set_view_size2();
    }
}


#[godot_api]
impl MainView {

    fn set_view_size2( &mut self) {
        self.base_mut().set_stretch_shrink( ResolutionManaterR::singleton().bind().multiplier );
        let scale : Vector2 = Vector2::ONE * ResolutionManaterR::singleton().bind().scale;
        self.base_mut().set_scale( scale );
        self.base_mut().set_position( ResolutionManaterR::singleton().bind().vieweport_offset.to_vector2() );
        self.base_mut().set_size( ResolutionManaterR::singleton().bind().viewport_resolution.to_vector2() );
    }


}
