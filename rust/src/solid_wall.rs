use godot::obj::WithBaseField;
use godot::prelude::*;
use godot::classes::{ Polygon2D, IPolygon2D, Geometry2D, StaticBody2D, CollisionPolygon2D };
use crate::utils;


#[derive(GodotClass)]
#[class(init,base=Polygon2D)]
pub struct SolidWall {
    #[var]
    shadow_poly : PackedVector2Array,

    base: Base<Polygon2D>
}



#[godot_api]
impl IPolygon2D for SolidWall {

    fn ready( &mut self ){
        let temp_polygons : Array<PackedVector2Array> = Geometry2D::offset_polygon( &mut Geometry2D::singleton(), &self.base().get_polygon(), -10.0 );

        if temp_polygons.len() > 1 {
            godot_warn!( "WALL IS SPLIT INTO MULTIPLE SHADOW POLYGONS. ONLY FIRST ONE IS USED." );
        }

        self.shadow_poly = match temp_polygons.get(0) {
            Some( shape ) => shape,
            None => {
                godot_warn!( "WALL IS TOO SMALL FOR SHADOW." );
                let mut shape = PackedVector2Array::new();
                shape.resize(3);
                shape.fill( Vector2::ZERO );
                shape = utils::integer_polygon( &shape );
                shape
            }
        };

        let mut collider : Gd<StaticBody2D> = StaticBody2D::new_alloc();
        let mut collider_shape : Gd<CollisionPolygon2D> = CollisionPolygon2D::new_alloc();
        collider_shape.set_polygon( &self.base().get_polygon() );

        collider.add_child( &collider_shape );
        self.base_mut().add_child( &collider );
    }



}

impl SolidWall {

    pub fn get_shadowpoly( &self) ->PackedVector2Array {
        return self.shadow_poly.clone();
    }
}
