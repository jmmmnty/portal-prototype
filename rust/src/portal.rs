
use godot::classes::sub_viewport::UpdateMode;
use godot::prelude::*;
use godot::classes::{ Area2D, IArea2D, Polygon2D, CollisionShape2D, SubViewport, Camera2D, Geometry2D, SegmentShape2D, Texture2D };
use godot::classes::viewport::{DefaultCanvasItemTextureFilter, DefaultCanvasItemTextureRepeat};
use godot::classes::camera_2d::{AnchorMode, Camera2DProcessCallback};

const POINT_LEFT : Vector2 = Vector2::ZERO;

#[derive(GodotClass)]
#[class( base=Area2D)]
pub struct Portal {
    #[export]
    pub other_side : Option< Gd<Portal> >,
    #[export]
    point_right : Vector2,

    #[var]
    pub occlusion_polygon : PackedVector2Array,

    normal : Vector2,

    /// Rotation on teleport
    #[var]
    pub rotation_transform : Transform2D,

    /// Transforms from origin of this side to origin of other side
    teleport_transform : Transform2D,

    /// Shadow of the portal in overlay viewport
    #[var]
    pub projection : Gd<Polygon2D>,

    /// Collider that objects use to detect they are near portal
    plane_collision : Gd<CollisionShape2D>,

    /// SubViewport that sees area around this portal
    subview : Gd<SubViewport>,

    /// Camera that sees area around this portal
    subview_camera : Gd<Camera2D>,

    base: Base<Area2D>
}


#[godot_api]
impl IArea2D for Portal {

    fn init( base : Base<Area2D> ) -> Self {
        Self {
            other_side : Option::None,
            point_right : Vector2::ZERO,
            occlusion_polygon : PackedVector2Array::new(),
            normal : Vector2::ZERO,
            rotation_transform : Transform2D::IDENTITY,
            teleport_transform : Transform2D::IDENTITY,
            projection : Polygon2D::new_alloc(),
            plane_collision : CollisionShape2D::new_alloc(),
            subview : SubViewport::new_alloc(),
            subview_camera : Camera2D::new_alloc(),
            base,
        }
    }

    fn ready( &mut self ){
        assert!( self.other_side.is_some(), " Other side of portal is undefined" );
        assert!( self.point_right.length_squared() == self.other_side.as_ref().unwrap().bind().point_right.length_squared() , " Two paired portals mismatch size" );
        // TODO: Check that portal.other_side = self

        self.base_mut().set_collision_layer( 16 );
        self.base_mut().set_monitoring( true );

        // Crete collision shape for proximity detection
        let mut segm : Gd<SegmentShape2D> = SegmentShape2D::new_gd();
        segm.set_b( self.point_right );
        self.plane_collision.set_shape( &segm );
        let coll = self.plane_collision.clone();
        self.base_mut().add_child( &coll );

        // Create subview for rendering
        let world = self.base().get_world_2d().expect( "Portals must exist in a world" );
        self.subview.set_world_2d( &world );
        self.subview.set_snap_2d_transforms_to_pixel(true);
        self.subview.set_default_canvas_item_texture_filter( DefaultCanvasItemTextureFilter::NEAREST );
        self.subview.set_default_canvas_item_texture_repeat( DefaultCanvasItemTextureRepeat::ENABLED );
        let view = self.subview.clone();
        self.base_mut().add_child( &view );

        // Create camera for the subview
        self.subview_camera.set_anchor_mode( AnchorMode::FIXED_TOP_LEFT );
        self.subview_camera.set_process_callback( Camera2DProcessCallback::PHYSICS );
        let cam = self.subview_camera.clone();
        self.subview.add_child( &cam );

        self.normal = self.point_right.orthogonal();
        self.rotation_transform = self.rotation_transform();
        self.teleport_transform = self.teleport_transform();

    }

}


#[godot_api]
impl Portal {


    /// Connects two portals together
    /// Must be called later in initialization when all portals have had time to initialize
    pub fn connect_signals( &mut self ) {
        let tx : Gd< Texture2D > = self.other_side.as_ref().unwrap().bind().subview.get_texture().unwrap().upcast();
        let pos : Vector2 = self.base().get_global_position();
        let rot : f32 = self.rotation_transform.rotation();
        self.projection.set_y_sort_enabled(true);
        self.projection.set_texture( &tx );
        self.projection.set_position( pos );
        self.projection.set_texture_rotation( rot );
    }

    pub fn get_occlusion_polygon2( &self ) ->PackedVector2Array {
        return self.occlusion_polygon.clone();
    }

    pub fn other_side( &self ) -> Gd<Portal> {
        return self.other_side.as_ref().unwrap().clone();
    }

    /// Returns true if point is in between the portal endpoints
    /// Works only when point is close to portal relative to portal size
    /// * `point` is position in global coordinates
    pub fn point_is_in_portal( &self, point : Vector2 ) ->bool {
        // point, portal_left and portal_right form a triangle.
        // Point is in between if side "d" is the longest
        let local : Vector2 = self.base().get_global_position() - point;
        let d : f32 = self.point_right.length();
        let a : f32 = local.length();
        let b : f32 = ( self.point_right + local ).length();

        return d > a && d > b;
    }

    /// * `point` is in global coordinates
    fn distance_from_plane( &self, point : Vector2 ) ->f32{
        let closest_point : Vector2 = Geometry2D::get_closest_point_to_segment( &mut Geometry2D::singleton(), point, self.base().get_global_position(), self.base().get_global_position() + self.point_right );
        return closest_point.distance_to(point );
    }


    /// Tells which side of the portal a point is
    /// Returns -1, 0, 1
    /// -1 is front side
    /// +1 is back side
    /// 0 is right on top of the portal
    /// * `point` is in local coordinates
    pub fn portal_side_local( &self, point : &Vector2 ) -> i32{
        let tmp : f32 = point.dot( self.normal );
        if tmp.abs() < 0.1{
            return 0;
        }
        return tmp.sign() as i32;
    }


    /// Tells which side of the portal a point is
    /// Returns -1, 0, 1
    /// -1 is front side
    /// +1 is back side
    /// 0 is right on top of the portal
    /// * `point` is in global coordinates
    pub fn portal_side( &self, point : Vector2 ) -> i32{
        let local_point : Vector2 = point - self.base().get_global_position();
        return self.portal_side_local( &local_point );
    }

    /// Returns area occluded by the portal as seen from view pos.
    /// * `pos` and `view_area` in global coordinates.
    /// * Return polygon is in portal local coordinates.
    pub fn occluded_area( &self, pos : Vector2, &view_area :& PackedVector2Array ) ->PackedVector2Array {


        let view_size : f32 = ( view_area[0] - view_area[2] ).length();
        let in_portal : bool = self.point_is_in_portal( pos );
        let dist : f32 = self.distance_from_plane( pos );

        // Work in portal local coordinates
        let local_view_pos : Vector2 = (pos - self.base().get_global_position() ).round();

        let mut view_area_local : PackedVector2Array = PackedVector2Array::new();
        view_area_local.resize( view_area.len() );

        let mut tranform : Transform2D = Transform2D::from_angle_origin( 0.0, self.base().get_global_position() );
        tranform = tranform.affine_inverse();

        for index in 0..view_area.len() {
            view_area_local[index] =  tranform * view_area[index];
        }

        // Construct the polygon

        let mut polygon : PackedVector2Array = PackedVector2Array::new();
        polygon.resize( 4 );
        polygon[0] = POINT_LEFT;
        polygon[1] = self.point_right;
        // Extensions from view pos view area edges and beyond.
        polygon[2] = self.point_right + ( self.point_right - local_view_pos ).normalized() * view_size / 2.0;
        polygon[3] = POINT_LEFT       + ( POINT_LEFT       - local_view_pos ).normalized() * view_size / 2.0;

        // Extra points in view corners that need to be included
        if dist < 2.0 && in_portal{
            // This works if player is right on top of the portal
            let player_side : i32 = self.portal_side( pos );

            for index in 0..view_area_local.len() {
                if self.portal_side_local( &view_area_local[index] ) != player_side {
                    polygon.push( view_area_local[index] );
                }
            }
        }else {
            // This works if player is some distance away from portal
            for index in 0..view_area_local.len() {
                if segments_intersect( POINT_LEFT, self.point_right, local_view_pos, view_area_local[index]) {
                    polygon.push( view_area_local[index] );
                }
            }
        }

        polygon = Geometry2D::convex_hull( &mut Geometry2D::singleton(), &polygon );

        let thing : Array< PackedVector2Array > = Geometry2D::intersect_polygons( &mut Geometry2D::singleton(), &polygon, &view_area_local );

        if thing.len() == 1{
            return thing.at(0);
        } else if thing.len() > 1{
            // TODO: Do something to this
            godot_warn!( "HOLE IN PORTAL SHADOW");
            return thing.at(0);
        } else {
            // Portal not visible at all
            let ret : PackedVector2Array = PackedVector2Array::new();
            return ret;
        }
    }


    /// Update portal for new player position
    /// * `pos` is in global coordinates
    /// * `view` is in global coordinates
    pub fn update_position( &mut self, pos : Vector2, view :& PackedVector2Array ){
        self.occlusion_polygon = self.occluded_area( pos, view );

        if self.occlusion_polygon.len() == 0 {
            // Portal not visible
            let empty_poly : PackedVector2Array = PackedVector2Array::from(&[Vector2::ZERO; 3]);
            self.projection.set_polygon( &empty_poly );
            self.other_side.as_mut().unwrap().bind_mut().update_subview_size( &Vector2::ZERO );
            return;
        }

        self.projection.set_polygon( &self.occlusion_polygon );

        let mut occl : PackedVector2Array = PackedVector2Array::new();
        occl.resize( self.occlusion_polygon.len() );

        for index in 0..self.occlusion_polygon.len() {
            occl[index] = self.rotation_transform * self.occlusion_polygon[index];
        }

        let offset : Vector2 = self::polygon_corner( &occl ).floor();

        // Camere is always at origin of the portal. But the shadow may not be there
        // So the camera polygon needs to add the endpoints
        let mut view_poly : PackedVector2Array = self.occlusion_polygon.clone();
        view_poly.push( POINT_LEFT );
        view_poly.push( self.point_right );

        let mut rotated_view : PackedVector2Array = PackedVector2Array::new();
        rotated_view.resize( view_poly.len() );

        for index in 0..view_poly.len() {
            rotated_view[index] = self.rotation_transform * view_poly[index];
        }

        let view_size : Vector2 = polygon_size( &rotated_view ).ceil();



        let os  = self.other_side.as_mut().unwrap();
        os.bind_mut().update_cam_pos( offset );
        os.bind_mut().update_subview_size( &view_size );

        self.projection.set_texture_offset( -offset );
    }

    fn update_cam_pos( &mut self, new_offset : Vector2 ) {
        let new_pos : Vector2 = self.base().get_global_position() + new_offset;
        self.subview_camera.set_position( new_pos );
    }

    fn update_subview_size( &mut self, new_size : &Vector2 ) {
        self.subview.set_size( new_size.to_vector2i() );
    }


    /// Transform that handles rotation on teleportation
    fn rotation_transform( &self ) ->Transform2D {
        let mut ret : Transform2D = Transform2D::IDENTITY;

        // Rotation matrix
        // a, -b
        // b,  a
        // where
        // a = cos( angle )
        // b = sin( angle )
        // But instead of using trig functions we can calculate like this to avoid
        // rounding errors from angle-radian-trig chain
        // Note that y is down and clockwise is positive

        let vec1 : Vector2 = self.point_right.normalized();
        let vec2 : Vector2 = self.other_side.as_ref().unwrap().bind().point_right.normalized();

        let r1 : f32 = vec1.y * vec2.y + vec1.x * vec2.x;
        let r2 : f32 = vec1.x * vec1.x + vec1.y * vec1.y;
        let r3 : f32 = vec2.x * vec1.y - vec2.y * vec1.x;

        let t1 : f32 = r1 / r2;
        let t2 : f32 = r3 / r2;

        ret.a.x =  t1;
        ret.a.y = -t2;
        ret.b.x =  t2;
        ret.b.y =  t1;

        return ret;
    }


    /// Transform that handles translation on teleportation
    fn teleport_transform( &self ) ->Transform2D{
        let mut ret : Transform2D = Transform2D::IDENTITY;
        ret.origin = self.other_side.as_ref().unwrap().get_global_position() - self.base().get_global_position();
        return ret;
    }

    /// Returns matching transform on other side of portal
    /// * `matrix` is transform on this side of portal in global coordinates
    pub fn transform_to_other_side( &self, matrix : Transform2D ) ->Transform2D {
        return self.other_side.as_ref().unwrap().get_global_transform() * self.rotation_transform * matrix * self.base().get_global_transform().affine_inverse()
    }


    /// Returns matching point on other side of portal
    /// * `point` is in global coordinates.
    pub fn point_to_other_side( &self, point : &Vector2 ) -> Vector2{
        return self.other_side.as_ref().unwrap().get_global_transform() * self.rotation_transform * self.base().get_global_transform().affine_inverse() * *point;

    }

    pub fn point_to_other_side_3d( &self, point : &Vector3 ) -> Vector3{
        let mut point_2d : Vector2 = Vector2 { x: point.x, y: point.y };
        point_2d = self.point_to_other_side( &point_2d );
        return Vector3 { x: point_2d.x, y: point_2d.y, z: point.z };

    }



    /// Returns vector rotated to the other side of the portal
    pub fn vector_rotated_to_other_side( &self, vector : &Vector2 ) -> Vector2 {
        return self.rotation_transform * *vector;
    }


    pub fn angular_velocity_to_other_side( &self, angular_velocity : &Vector3 ) -> Vector3 {
        let mut velocity : Vector2 = Vector2 { x: angular_velocity.x, y: angular_velocity.y };
        velocity = self.rotation_transform * velocity;
        return Vector3 { x: velocity.x, y: velocity.y, z: angular_velocity.z };
    }

    pub fn velocity_to_other_side_3d( &self, velocity : &Vector3 ) -> Vector3 {
        let mut velocity : Vector2 = Vector2 { x: velocity.x, y: velocity.y };
        velocity = self.rotation_transform * velocity;
        return Vector3 { x: velocity.x, y: velocity.y, z: 0.0 };
    }



    /// * `polygon` in global coordinates
    pub fn polygon_to_other_side( &self, polygon : PackedVector2Array ) ->PackedVector2Array {
        let mut ret : PackedVector2Array = PackedVector2Array::new();
        ret.resize( polygon.len() );
        let transform : Transform2D = self.other_side.as_ref().unwrap().get_global_transform() * self.rotation_transform * self.base().get_global_transform().affine_inverse();

        for index in 0..polygon.len() {
            ret[index] = transform * polygon[index];
        }

        return ret;
    }


    /// Returns view rect this portal sees from the other side
    pub fn get_view_rect( &self ) ->Rect2 {
        return self.other_side.as_ref().unwrap().bind().subview_camera.get_viewport_rect();
    }


    /// Returns camera pos this portal sees from the other side
    pub fn get_camera_pos( &self ) ->Vector2 {
        return self.other_side.as_ref().unwrap().bind().subview_camera.get_global_position();
    }



    pub fn teleported_camera( &mut self) {
        // these need to be set only when player (camera) teleports
        self.other_side.as_mut().unwrap().bind_mut().subview.set_update_mode( UpdateMode::ALWAYS );
    }

}

/// Returns true if the two segments intersect. Does not work on colinear segments.
fn segments_intersect( from_a : Vector2, to_a : Vector2, from_b : Vector2, to_b : Vector2 ) ->bool {

    fn ccw( a : Vector2, b : Vector2, c : Vector2 ) -> bool{
        return ( c.y - a.y ) * ( b.x - a.x) > ( b.y - a.y ) * ( c.x - a.x )
    }

    return ccw(from_a,from_b,to_b) != ccw(to_a,from_b,to_b) && ccw(from_a,to_a,from_b) != ccw(from_a,to_a,to_b);
}


/// Returns top left corner of polygon
fn polygon_corner( polygon : &PackedVector2Array) -> Vector2{
    assert!( polygon.len() >= 2, " Polygon must have at least 2 points in it" );
    let mut corner : Vector2 = polygon.get(0).unwrap(); // We know this point exists

    for index in 1..polygon.len() {
        corner.x = f32::min( corner.x, polygon[index].x );
        corner.y = f32::min( corner.y, polygon[index].y );
    }

    return corner;
}

/// Returns size of a polygon as distance between two furthest points that cover top rigth and bottom left corners
fn polygon_size( polygon : &PackedVector2Array ) ->Vector2{
    assert!( polygon.len() >= 2, " Polygon must have at least 2 points in it" );
    let mut min_point : Vector2 = polygon.get(0).unwrap(); // We know that these two points exist
    let mut max_point : Vector2 = polygon.get(0).unwrap();

    for index in 1..polygon.len() {
        min_point.x = f32::min( min_point.x, polygon[index].x );
        min_point.y = f32::min( min_point.y, polygon[index].y );
        max_point.x = f32::max( max_point.x, polygon[index].x );
        max_point.y = f32::max( max_point.y, polygon[index].y );
    }

    return max_point - min_point;
}

