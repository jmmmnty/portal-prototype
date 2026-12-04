use godot::obj::WithBaseField;
use godot::prelude::*;
use godot::classes::{ Node2D, Marker2D };
use crate::resolution_manager::ResolutionManaterR;
use crate::solid_wall::SolidWall;
use crate::utils::transform_polygon;
use crate::{portal::Portal, player_ball::PlayerBall, main_control::MainControl };



#[derive(GodotClass)]
#[class(init,base=Node2D)]
pub struct MapR {
    #[export]
    view_control : OnEditor< Gd<MainControl> >,
    #[export]
    spawn_point : OnEditor< Gd<Marker2D> >,
    #[export]
    player : OnEditor< Gd<PlayerBall> >,
    #[export]
    pub portals : Array< Gd<Portal> >,

    #[export]
    previous_camera_pos : Vector2,

    base: Base<Node2D>
}


#[godot_api]
impl INode2D for MapR {
    fn ready( &mut self ){
        self.portals = self.get_portals2();
        self.player.set_position( self.spawn_point.get_position() );
        self.player.signals().player_moved().connect_other( &self.to_gd(), Self::update_portals2 );
    }
}


#[godot_api]
impl MapR {

    /// Recursively finds all portals in map
    fn get_portals2( &self ) -> Array< Gd<Portal> > {
        let mut ret : Array< Gd<Portal> > = Array::<Gd<Portal>>::new();

        for child in self.base().get_children().iter_shared() {
            if let Ok(portal) = child.clone().try_cast::<Portal>() {
                ret.push(&portal);
            } else {
                // Assumes that portals are never child of portals
                ret.extend_array(&get_portals_node2(&child));
            }
        }

        return ret;
    }


    pub fn get_walls3( node :& Gd<Node> ) -> Array< Gd<SolidWall> > {
        let mut ret : Array< Gd<SolidWall> > = Array::<Gd<SolidWall>>::new();

        for child in node.get_children().iter_shared() {
            if let Ok(wall) = child.clone().try_cast::<SolidWall>() {
                ret.push(&wall);
            }
            // Assumes that wall can be child of wall
            ret.extend_array( &MapR::get_walls3(&child) );
        }
        return ret;
    }


    fn update_portals2( &mut self, pos : Vector2, rot : Transform2D ) {
        // var view : PackedVector2Array =  Transform2D( 0, pos) * ResolutionManaterR.viewport_polygon
        let mut view_poly = ResolutionManaterR::singleton().bind().viewport_polygon.clone();
        let mut trans = rot;
        trans.origin = pos;
        view_poly = transform_polygon( &view_poly, &trans);

        for mut portal in self.portals.iter_shared() {
            portal.bind_mut().update_position( pos, &view_poly );

        }
    }


}


fn get_portals_node2( node :& Gd<Node> ) -> Array< Gd<Portal> > {
    let mut ret : Array< Gd<Portal> > = Array::<Gd<Portal>>::new();

    for child in node.get_children().iter_shared() {
        if let Ok(portal) = child.clone().try_cast::<Portal>() {
            ret.push(&portal);
        } else {
            ret.extend_array(&get_portals_node2(&child));
        }
    }

    return ret;

}

