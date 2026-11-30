use godot::prelude::*;
use godot::classes::{ Control, IControl };
use crate::{ player_ball::PlayerBall, map::MapR, shadow_viewport::VisionViewport, overlay_container::OverlayContainer };



#[derive(GodotClass)]
#[class( init, base=Control)]
pub struct MainControl {

    #[export]
    player : OnEditor< Gd<PlayerBall> >,
    #[export]
    overlay : OnEditor< Gd<OverlayContainer > >,
    #[export]
    vision : OnEditor< Gd<VisionViewport > >,
    #[export]
    map : OnEditor< Gd<MapR > >,

    base: Base<Control>
}


#[godot_api]
impl IControl for MainControl {


    fn ready( &mut self ){
        self.connect_portals();
        self.connect_walls();

        self.player.signals().player_moved().connect_other( &self.to_gd(), Self::update_camera);
        self.player.signals().player_moved().connect_other( &self.overlay.clone().upcast(), OverlayContainer::sort_projections);
        self.player.signals().player_moved().connect_other( &self.to_gd(), Self::update_occlusion );

        // Hacky force everything to update
        self.player.call_deferred("emit_move", &[]);
    }
}

#[godot_api]
impl MainControl {

    fn update_camera( &mut self, pos : Vector2, rot : Transform2D ) {
        self.vision.bind_mut().update_camera( pos, rot );
        self.overlay.bind_mut().set_view(pos, rot );
    }

    fn update_occlusion( &mut self, pos : Vector2, _rot : Transform2D ) {
        let mut rect : Rect2 = self.player.get_viewport_rect();
        rect.position = pos - rect.size / 2.0;
        let portals = &self.map.bind().portals;
        self.vision.bind_mut().slice_occluders( portals, rect );
    }

    fn connect_walls( &mut self ) {
        for wall in MapR::get_walls3( &self.map.clone().upcast() ).iter_shared() {
            self.vision.bind_mut().add_wall( wall );
        }
    }

    fn connect_portals( &mut self ) {
        let portals = &self.map.bind_mut().portals;
        for portal in portals.iter_shared() {
            self.overlay.bind_mut().add_projection( portal.bind().projection.clone() );
        }

        for mut portal in portals.iter_shared() {
            portal.bind_mut().connect_signals();
        }
    }




}
