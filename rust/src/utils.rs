use core::f32;

use godot::prelude::*;
use godot::classes::KinematicCollision2D;



#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct UtislR {
}


#[godot_api]
impl UtislR {

    /// Returns rectangle polygon with 0,0 as its center
    fn centered_rect_polygon( size : &Vector2 ) -> PackedVector2Array {
        return centered_rect_polygon( &size );
    }

    /// Returns rectangle polygon with 0,0 as its center
    pub fn centered_square_polygon( width : i32 ) -> PackedVector2Array {
        let size : Vector2 = Vector2::ONE * width as f32;
        return UtislR::centered_rect_polygon( &size );
    }


    /// Returns circle polygon with specified shape. Centered at 0,0
    pub fn circle_polygon( sides : i32, radius : f32 ) -> PackedVector2Array {
        assert!( sides > 2, "Circle must have at least 2 sides");
        assert!( radius > 0.0, "Radius must be positive");

        let mut ret : PackedVector2Array = PackedVector2Array::new();
        ret.resize( sides as usize );

        for i in 0..sides{
            let angle : f32 = i as f32 * f32::consts::PI * 2.0 / sides as f32;
            ret[i as usize] = Vector2::from_angle( angle ) * radius;
        }
        return ret;
    }

    pub fn rotate_angular_velocity( angular_velocity : &Vector3, rotation : &Transform2D ) -> Vector3 {
        let mut velocity : Vector2 = Vector2 { x: angular_velocity.x, y: angular_velocity.y };
        velocity = *rotation * velocity;
        return Vector3 { x: velocity.x, y: velocity.y, z: angular_velocity.z };
    }

    pub fn is_shorter_collision2( coll_a : &Option< Gd<KinematicCollision2D> >, coll_b : &Option< Gd<KinematicCollision2D> > ) -> bool {
        assert!( coll_a.is_some() || coll_b.is_some(), " At least one collider must be valid" );
        if coll_a.is_none(){
            return false;
        }
        if coll_b.is_none(){
            return true;
        }
        // Both collisions exist at this point

        return coll_a.as_ref().unwrap().get_travel().length_squared() < coll_b.as_ref().unwrap().get_travel().length_squared();
    }


}





pub fn centered_rect_polygon( size : &Vector2 ) -> PackedVector2Array {

    let mut ret : PackedVector2Array = PackedVector2Array::new();
    ret.resize( 4 );

    let offset : Vector2 = Vector2 { x: -size.x / 2.0, y: -size.y / 2.0  };

    ret[0] = Vector2::ZERO + offset;
    ret[1] = Vector2 { x: size.x , y: 0.0  } + offset;
    ret[2] = Vector2 { x: size.x , y: size.y  } + offset;
    ret[3] = Vector2 { x: 0.0 , y: size.y  } + offset;

    return ret;
}

/// Returns rectangle that covers the polygon
pub fn get_polygon_rect( polygon : &PackedVector2Array ) ->Rect2 {
    let mut min_corner : Vector2 = polygon[0];
    let mut max_corner : Vector2 = polygon[0];

    for index in 1..polygon.len() {
        min_corner.x = f32::min( min_corner.x, polygon[index].x );
        min_corner.y = f32::min( min_corner.y, polygon[index].y );

        max_corner.x = f32::max( max_corner.x, polygon[index].x );
        max_corner.y = f32::max( max_corner.y, polygon[index].y );
    }

    let size : Vector2 = max_corner - min_corner;
    let position : Vector2 = min_corner;
    return Rect2 { position , size }
}


/// Rounds all points of a polygon into integers
pub fn integer_polygon( polygon : &PackedVector2Array ) -> PackedVector2Array {

    let mut ret : PackedVector2Array = PackedVector2Array::new();
    ret.resize( polygon.len() );

    for index in 0..polygon.len() {
        ret[index] = polygon[index].round();
    }
    return ret;
}


/// Converts vector 2 to vector 3. z-direction is set to zero.
pub fn vec2_to_vec3( vec : &Vector2 ) ->Vector3 {
    return Vector3 { x: vec.x, y: vec.y, z: 0.0 }
}

pub fn transform_polygon( polygon : &PackedVector2Array, transform : &Transform2D ) ->PackedVector2Array {
    let mut ret : PackedVector2Array = PackedVector2Array::new();
    ret.resize( polygon.len() );

    for index in 0..ret.len() {
        ret[index] = *transform * polygon[index];
    }

    return ret;
}
