use godot::prelude::*;
use godot::classes::{ Area2D, KinematicCollision2D, Geometry2D, CollisionPolygon2D, CollisionShape2D, Polygon2D };
use crate::player_ball::PlayerBall;
use crate::{portal::Portal, ball::Ball, utils };
use godot::obj::WithBaseField;
use crate::{ remote_copy::{RemoteCopy, Orig}  };
use core::f32;

const MAX_SLIDES : i32 = 4;
const SPEED : f32 = 150.0;

// Thing that is able to move
pub trait Mobile : WithBaseField {
    fn get_global_position( &self ) -> Vector2;
    fn set_global_position( &mut self, new_pos : Vector2);

    fn get_global_transform( &self ) ->Transform2D;

    fn get_rotation( &self ) ->Quaternion;
    fn set_rotation( &mut self, rotation : Quaternion );

    fn get_friction( &self ) -> f32;
    fn get_mass(  &self ) -> f32;
    fn get_diameter(  &self ) -> i32;
    fn get_bounciness( &self ) -> f32;

    fn get_angular_velocity( &self ) -> Vector3;
    fn set_angular_velocity( &mut self, new_w : Vector3 );

    fn get_portal_shadow( &self ) -> &PackedVector2Array;
    fn set_portal_shadow( &mut self, new_shadow : PackedVector2Array );

    fn get_view_poly( &self ) -> &PackedVector2Array;
    fn get_view_rotation( &self ) ->Transform2D;
    fn set_view_rotation( &mut self, new_rotation : Transform2D );


    /// Returns collision polygon that approximates normal collision shape
    fn get_approx_collision( &self ) -> &PackedVector2Array;
    /// Sets collision shape used when near portal
    fn set_approx_collision( &mut self, new_shape : &PackedVector2Array );

    /// Returns polygon that covers the whole visual shape
    fn get_approx_visuals( &self ) -> &PackedVector2Array;
    /// Sets visual shape used when near portal.
    fn set_approx_visuals( &mut self, new_shape : &PackedVector2Array );

    fn get_remote_collider( &self ) -> Gd<CollisionPolygon2D>;

    fn get_near_portal( &self ) ->Option<Gd<Portal>>;
    fn set_near_portal( &mut self, new_portal : Option<Gd<Portal>> );

    fn get_collision_shape( &mut self) -> Gd<CollisionShape2D>;
    fn get_clipped_collision_shape( &mut self) -> Gd<CollisionPolygon2D>;

    fn get_remote_visual( &mut self ) -> Gd<Polygon2D>;
    fn get_remote_copty( &self ) -> Gd<RemoteCopy>;

    /// Just the normal Godot move_and_collide(). Does not handle portals.
    fn move_and_collide( &mut self, motion : Vector2 ) -> Option<Gd<KinematicCollision2D>>;

    fn create_nodes( &mut self );

    fn move_and_slide( &mut self, delta : f32, velocity : Vector2 ) -> f32 {
        let mut motion_vector : Vector2 = velocity * delta;
        let mut total_travel : f32 = 0.0;

        match self.get_near_portal() {
            None => {
                // No portal nearby. No remote copy. Normal simple collision
                for _ in 0..MAX_SLIDES {
                    let collision : Option<Gd<KinematicCollision2D>> = self.move_and_collide( motion_vector );

                    match collision {
                        Some(c) => {
                            total_travel += c.get_travel().length();
                            motion_vector = self.handle_collision(motion_vector, c , false );
                        },
                        None => {
                            total_travel += motion_vector.length();
                            break;
                        }
                    }
                }
            }
            Some( near_portal ) => {
                // Portal nearby. Remote copy is active and may be involved in collision

                for _ in 0..MAX_SLIDES {
                    let motion_vector_copy : Vector2 = near_portal.bind().vector_rotated_to_other_side( &motion_vector );
                    let col : Option<Gd<KinematicCollision2D>> = self.move_and_collide( motion_vector );
                    let col_copy : Option<Gd<KinematicCollision2D>> = self.get_remote_copty().bind_mut().base_mut().move_and_collide( motion_vector_copy );

                    if col.is_none() && col_copy.is_none() {
                        // No collisions. All done
                        total_travel += motion_vector.length();
                        let t = near_portal.bind().transform_to_other_side( self.get_global_transform() );
                        self.get_remote_copty().set_global_transform( t );
                        break;
                    }
                    let collision : Gd<KinematicCollision2D>;
                    let through_portal : bool;

                    if utils::UtislR::is_shorter_collision2( &col, &col_copy ){
                        // Real collided first
                        collision = col.unwrap();
                        let t = near_portal.bind().transform_to_other_side( self.get_global_transform() );
                        self.get_remote_copty().set_global_transform( t );
                        total_travel += collision.get_travel().length();
                        through_portal = false;
                    } else {
                        // Copy collided first
                        collision = col_copy.unwrap();
                        through_portal = true;
                        let pos_at_impact = near_portal.bind().other_side.as_ref().unwrap().bind().point_to_other_side( &self.get_remote_copty().bind().base().get_position() );
                        self.set_global_position( pos_at_impact );
                    }

                    total_travel += collision.get_travel().length();
                    motion_vector = self.handle_collision(motion_vector, collision , through_portal );
                }

            }

        }
        return total_travel;
    }

    /// Returns true if teleport occured
    fn move2( &mut self, direction : Vector2, stop : bool, delta : f64 ) -> bool {
        let mut teleported : bool = false;

        let controlled : bool = stop || direction.length_squared() != 0.0;


        if stop {
            self.set_angular_velocity( self.get_angular_velocity().lerp( Vector3::ZERO, delta as f32 * 16.0  )  );
        } else if direction.length_squared() > 0.0  {
            let mut target : Vector3 = Vector3::ZERO;
            target.x = ( self.get_view_rotation() * direction ).x;
            target.y = ( self.get_view_rotation() * direction ).y;
            target *= SPEED;
            let target_linear : Vector3 = self.get_linear_3d().lerp( target, delta as f32 * 8.0 );
            self.set_angular_velocity( Ball::linear_to_angular( target_linear, self.get_angular_velocity().z, self.get_diameter() as f32 ) );
        }



        let velocity : Vector2 = self.get_linear_2d();
        let dist : f32;

        if self.get_near_portal().is_some(){
            let mut near_portal : Gd<Portal> = self.get_near_portal().as_mut().unwrap().clone();

            // Clip collision before moving so walls can be ignored
            let mut offset : Vector2 = delta as f32 * velocity;
            let portal_pos : Vector2 = near_portal.get_global_position();
            let portal_shadow : PackedVector2Array = self.get_portal_shadow().clone();
            self.clip_collision( &portal_shadow, portal_pos, offset );

            // IDK if this is necessary
            let old_portal_side : i32 = near_portal.bind().portal_side( self.get_global_position() );
            let old_pos : Vector2 = self.get_global_position();

            dist = self.move_and_slide( delta as f32, velocity );
            self.apply_spinning2( self.get_global_position() - old_pos, delta as f32 );

            let mut new_portal_side : i32 = near_portal.bind().portal_side( self.get_global_position() );

            // Not allowed to be right on top of portal
            if new_portal_side == 0 {
                let pos : Vector2 = self.get_global_position();
                self.set_global_position( pos + velocity.normalized_or_zero() );
                new_portal_side = near_portal.bind().portal_side( self.get_global_position() );
                assert!( new_portal_side != 0, "STILL STANDING ON TOP OF PORTAL" )
            }


            let in_portal : bool = near_portal.bind().point_is_in_portal( self.get_global_position() );



            if new_portal_side != old_portal_side && in_portal {
                godot_print!( "TELEPORT");

                self.set_angular_velocity( near_portal.bind().angular_velocity_to_other_side( &self.get_angular_velocity() ) );
                let rotation : f32 = -near_portal.bind().rotation_transform.rotation();
                let z_quarternion : Quaternion = Quaternion::from_axis_angle(Vector3::BACK, rotation );
                self.set_rotation( self.get_rotation() * z_quarternion );
                self.apply_rotation2();

                let old_pos : Vector2 = self.get_global_position();
                let new_pos : Vector2 = near_portal.bind().point_to_other_side( &old_pos );
                self.set_view_rotation( self.get_view_rotation() * near_portal.bind().rotation_transform );
                self.set_near_portal( near_portal.bind().other_side.clone() );
                self.set_global_position( new_pos );


                let t = self.get_near_portal().as_ref().unwrap().bind().transform_to_other_side( self.get_global_transform() );
                self.get_remote_copty().set_global_transform( t );

                near_portal = self.get_near_portal().as_mut().unwrap().clone();

                teleported = true;
            } else {
                offset = Vector2::ZERO;
                teleported = false;
            }


            let my_pos : Vector2 = self.get_global_position();
            let v : PackedVector2Array = utils::transform_polygon( &self.get_view_poly(), &Transform2D::from_angle_origin( 0.0, my_pos ) );
            self.set_portal_shadow( near_portal.bind().occluded_area( my_pos, &v ) );

            let portal_pos : Vector2 = near_portal.bind().base().get_global_position();
            let portal_shadow : PackedVector2Array = self.get_portal_shadow().clone();

            self.clip_collision( &portal_shadow, portal_pos, offset );
            self.clip_visuals( portal_pos, &portal_shadow);

        } else {
            let old_pos : Vector2 = self.get_global_position();
            dist = self.move_and_slide(delta as f32, velocity );
            self.apply_spinning2( self.get_global_position() - old_pos, delta as f32 );
        }

        if !controlled{
            self.apply_friction2(dist, delta as f32 );
        }

        return teleported;
    }

    fn apply_spinning2( &mut self, distance : Vector2, delta : f32 ) {
        let x_rotation : f32 =  distance.y / self.get_diameter() as f32 * f32::consts::PI;
        let y_rotation : f32 = -distance.x / self.get_diameter() as f32 * f32::consts::PI;
        let z_rotation : f32 = self.get_angular_velocity().z * delta;

        let x_quaternion : Quaternion = Quaternion::from_axis_angle(Vector3::RIGHT, x_rotation );
        let y_quaternion : Quaternion = Quaternion::from_axis_angle(Vector3::UP,    y_rotation );
        let z_quaternion : Quaternion = Quaternion::from_axis_angle(Vector3::BACK,  z_rotation );

        self.set_rotation( self.get_rotation() * x_quaternion * y_quaternion * z_quaternion );

        self.apply_rotation2();
    }

    // VIsually apply rotation
    fn apply_rotation2( &mut self );

    /// motion = distance moved
    /// through_portal = true if collision happens on other side of portal from self's point of view. So remote copy of self did colliding.
    fn handle_collision( &mut self, mut motion : Vector2, collision : Gd<KinematicCollision2D>, through_portal : bool ) ->Vector2 {

        let mut collision2 : Collision = Collision { position: collision.get_position() , normal: collision.get_normal(), remainder : collision.get_remainder() };
        // True if collider B is behind portal
        let mut behind_portal : bool = false;

        let mut portal : Option< Gd<Portal >> = None;

        if through_portal {
            // remote copy of A hits real B
            portal = self.get_near_portal();
            collision2.normal = portal.as_ref().unwrap().bind().other_side.as_ref().unwrap().bind().vector_rotated_to_other_side( &collision2.normal );
            collision2.position = portal.as_ref().unwrap().bind().other_side.as_ref().unwrap().bind().point_to_other_side( &collision2.position );
            behind_portal = true;

        }


        // TODO this feels wrong
        if let Ok( remote ) = collision.get_collider().clone().unwrap().try_cast::< RemoteCopy >(){
            // Collider A hits copy of collider B
            portal = self.get_near_portal();
            behind_portal = true;

            match &remote.bind().original2 {
                Orig::None => {
                    godot_error!( "Somehow collided with remote copy with no original!" );
                    // This must never happen. The next line is just to make compiler happy
                    return Vector2::ZERO;
                } Orig::Ball(b) => {
                    return self.collision3( (*b).clone(), collision2, behind_portal, portal );
                } Orig::Player(b) => {
                    return self.collision3( (*b).clone(), collision2, behind_portal, portal );
                }
            }

        } else if let Ok( collider ) = collision.get_collider().clone().unwrap().try_cast::< Ball >(){
            // Collider A hits collider B (ball)
            return self.collision3( collider, collision2, behind_portal, portal );
        } else if let Ok( collider ) = collision.get_collider().clone().unwrap().try_cast::< PlayerBall >(){
            // Collider A hits collider B (PlayerBall)
            return self.collision3( collider, collision2, behind_portal, portal );
        } else {
            // Collision with wall or other static thing
            let reflect : Vector2 = motion.bounce( collision2.normal );
            let angle : f32 = motion.angle_to(reflect );
            let mut motion_transform : Transform2D = Transform2D::IDENTITY;
            motion_transform = motion_transform.rotated( angle ) * self.get_bounciness();
            motion = motion_transform * motion;

            self.set_angular_velocity( utils::UtislR::rotate_angular_velocity( &self.get_angular_velocity(), &motion_transform ) );

            let vel_normal : Vector2 = self.get_linear_2d().project( collision2.normal );
            self.on_collision_audio( collision2.position, vel_normal.length() );
            return motion;
        }
    }

    fn collision3<T:Mobile>( &mut self, mut collider_b : Gd<T>, collision : Collision, behind_portal : bool, portal : Option< Gd<Portal >> ) -> Vector2{
        let mut rcollider_a : Collider = Collider::create4( self );
        let mut rcollider_b = Collider::create5(  collider_b.clone() );

        if behind_portal {
            // Collider B is behind portal.
            rcollider_b.position = portal.as_ref().unwrap().bind().other_side.as_ref().unwrap().bind().point_to_other_side_3d( &rcollider_b.position );
            rcollider_b.apply_rotation( portal.as_ref().unwrap().clone() );
        }

        let magnitude : f32 = Ball::collision2( &mut rcollider_a, &mut rcollider_b , &collision );

        if behind_portal {
            rcollider_b.apply_rotation( portal.unwrap().clone() );
        }
        collider_b.bind_mut().set_angular_velocity( rcollider_b.angular_velocity );

        self.set_angular_velocity( rcollider_a.angular_velocity );
        self.on_collision_audio( collision.position, magnitude );
        return Vector2 { x: rcollider_a.velocity.x , y: rcollider_a.velocity.y }.normalized() * collision.remainder.length();

    }

    /// Returns magnitude of impact
    fn collision2( collider_a : &mut Collider, collider_b : &mut Collider, collision : &Collision ) -> f32{
        let mut ang_vel_a : Vector3 = collider_a.angular_velocity;
        let mut ang_vel_b : Vector3 = collider_b.angular_velocity;

        let bounce : f32 = ( collider_a.bounciness + collider_b.bounciness ) / 2.0;

        let normal : Vector3 = utils::vec2_to_vec3( &collision.normal);

        let mut vel_a3 : Vector3 = collider_a.velocity;
        let mut vel_b3 : Vector3 = collider_b.velocity;

        let vel_rel : Vector3 = vel_b3 - vel_a3;

        if vel_rel.project(normal ).length_squared() > 0.0 && vel_rel.dot(normal) < 0.0{
            return 0.0;
        }

        let moment_a : f32 = collider_a.mass * collider_a.diameter * collider_a.diameter / 10.0;
        let moment_b : f32 = collider_b.mass * collider_b.diameter * collider_b.diameter / 10.0;

        let coll_a_pos : Vector3 = collider_a.position;
        let coll_b_pos : Vector3 = collider_b.position;

        let rel_a : Vector3 = coll_a_pos - utils::vec2_to_vec3( &collision.position );
        let rel_b : Vector3 = coll_b_pos - utils::vec2_to_vec3( &collision.position );

        // Tangential velocities
        let vel_t_a : Vector3 = vel_a3 + ang_vel_a.cross( rel_a );
        let vel_t_b : Vector3 = vel_b3 + ang_vel_b.cross( rel_b );

        // normal velocity
        let vel_n_a : Vector3  = vel_a3.project(normal );
        let vel_n_b : Vector3  = vel_b3.project(normal );

        let dv : Vector3 = vel_t_b - vel_t_a;



        let tmp : Vector3 = ( 1.0/moment_a * rel_a.cross(normal) ).cross(rel_a )
        + ( 1.0/moment_b * rel_b.cross(normal) ).cross(rel_b );

        let constraint_mass : f32 = 1.0 / collider_a.mass + 1.0 / collider_b.mass
        +normal.dot( tmp );

        if constraint_mass > 0.0 {
            let jn : f32 = -dv.dot(normal) * ( 1.0 + bounce ) / constraint_mass;

            vel_a3 -= normal * ( jn / collider_a.mass );
            vel_b3 += normal * ( jn / collider_b.mass );

            ang_vel_a = Ball::linear_to_angular( vel_a3, ang_vel_a.z, collider_a.diameter );
            ang_vel_b = Ball::linear_to_angular( vel_b3, ang_vel_b.z, collider_b.diameter );

            let diam_a : f32 = collider_a.diameter;
            let diam_b : f32 = collider_b.diameter;

            collider_a.angular_velocity = Ball::linear_to_angular( vel_a3, ang_vel_a.z, diam_a );
            collider_b.angular_velocity = Ball::linear_to_angular( vel_b3, ang_vel_b.z, diam_b );

            collider_a.velocity = vel_a3;
            collider_b.velocity = vel_b3;

            return f32::max( vel_n_a.length(), vel_n_b.length() )
        }
        return 0.0;
    }

    fn on_collision_audio( &mut self, _pos : Vector2, instensity : f32 );

    fn clip_poly_to_portal( &self, to_clip : &PackedVector2Array, portal_shape : &PackedVector2Array, portal_global_pos : Vector2, offset : Vector2 ) ->Array<PackedVector2Array> {
        let r : Vector2 = portal_global_pos.round() - self.get_global_position();
        let tranform : Transform2D = Transform2D::from_angle_origin( 0.0, -offset + r );

        let mut clipper : PackedVector2Array = PackedVector2Array::new();
        clipper.resize( portal_shape.len() );

        for index in 0..portal_shape.len() {
            clipper[index] = tranform * portal_shape[index];
        }

        let clipped : Array<PackedVector2Array> = Geometry2D::clip_polygons( &mut Geometry2D::singleton() , &to_clip , &clipper );

        if clipped.len() > 1  {
            godot_print!( "To clip: {to_clip}");
            godot_print!( "Portal: {clipper}");
            godot_print!( "Clipped: {clipped}");
        }

        return clipped;
    }

    fn clip_visuals( &mut self, portal_global_pos : Vector2, portal_shape : &PackedVector2Array ) {
        let clipped : Array<PackedVector2Array> = self.clip_poly_to_portal( self.get_approx_visuals(), &portal_shape, portal_global_pos, Vector2::ZERO );

        if clipped.len() > 1  {
            // TODO choose the correct shape
            godot_warn!( "VISUAL SHAPE HAS HOLES IN IT" );
            godot_print!( "HV: {clipped}" );
        }

        let shape : PackedVector2Array = match clipped.get(0) {
            Some( s ) => s,
            None =>{
                // Completely covered. No shape
                let mut shape : PackedVector2Array = PackedVector2Array::new();
                shape.resize(3);
                shape.fill( Vector2::ZERO );
                shape
            }
        };

        // Remote copy visual is just inverse of normal
        let remote_clipped : Array<PackedVector2Array> = Geometry2D::exclude_polygons( &mut Geometry2D::singleton(), &self.get_approx_visuals(), &shape );

        if remote_clipped.len() > 1  {
            // TODO choose the correct shape
            godot_warn!( "REMOTE VISUAL SHAPE HAS HOLES IN IT" );
            godot_print!( "HV: {clipped}" );
        }

        let remote_shape : PackedVector2Array = match remote_clipped.get(0) {
            Some( s ) => s,
            None =>{
                // Completely covered. No shape
                let mut shape : PackedVector2Array = PackedVector2Array::new();
                shape.resize(3);
                shape.fill( Vector2::ZERO );
                shape
            }
        };

        self.set_approx_visuals( &shape );
        self.get_remote_visual().set_polygon( &remote_shape );
    }

    fn clip_collision( &mut self, portal_shape : &PackedVector2Array, portal_global_pos : Vector2, offset : Vector2 ) {
        let clipped : Array<PackedVector2Array> = self.clip_poly_to_portal( &self.get_approx_collision(), &portal_shape, portal_global_pos, offset );

        if clipped.len() > 1  {
            // TODO choose the correct shape
            godot_warn!( "COLLISION SHAPE HAS HOLES IN IT" );
        }

        let shape : PackedVector2Array = match clipped.get(0) {
            Some( s ) => s,
            None =>{
                // Completely covered, no shape
                let mut shape : PackedVector2Array = PackedVector2Array::new();
                shape.resize(3);
                shape.fill( Vector2::ZERO );
                shape
            }
        };

        let remote_clipped : Array<PackedVector2Array> = Geometry2D::exclude_polygons( &mut Geometry2D::singleton(), self.get_approx_collision(), &shape );

        if remote_clipped.len() > 1  {
            // TODO choose the correct shape
            godot_warn!( "REMOTE COPY COLLISION SHAPE HAS HOLES IN IT" );
        }

        match remote_clipped.get(0) {
            Some( shape ) => {
                self.get_remote_collider().set_disabled( false );
                self.get_remote_collider().set_polygon( &shape );
            },
            None =>{
                // Completely covered, no shape
                let mut shape : PackedVector2Array = PackedVector2Array::new();
                shape.resize(3);
                shape.fill( Vector2::ZERO );
                self.get_remote_collider().set_disabled( true );
                self.get_remote_collider().set_polygon( &shape );
            }
        };

        self.set_approx_collision( &shape );
    }

    // TODO These ball functions should probably be in their own trait

    // Linear to angular
    fn linear_to_angular( linear_vel : Vector3, spin : f32, diameter : f32 ) ->Vector3 {
        let mut angular = linear_vel.cross(Vector3::FORWARD) * 2.0 / diameter;
        angular.z = spin;
        return angular;
    }

    fn get_linear_3d( &self ) -> Vector3 {
        let linear : Vector2 = self.get_linear_2d();
        return Vector3 { x: linear.x, y: linear.y , z: 0.0 };
    }

    fn get_linear_2d( &self ) -> Vector2 {
        let linear : Vector3 = self.get_angular_velocity().cross(Vector3::BACK) * self.get_diameter() as f32 / 2.0;
        let lin_2d : Vector2 = Vector2 { x: linear.x, y: linear.y };
        return lin_2d;
    }

    /// KE in linear motion
    fn get_translation_kinetic_energy(&self) -> f32 {
        let v_lin : Vector2 = self.get_linear_2d();
        return self.get_mass() * v_lin.length_squared() / 4.0;
    }

    // KE in rotation. Not including spin
    fn get_rotation_kinetic_energy( &self ) -> f32  {
        let w : Vector2 = Vector2 { x: self.get_angular_velocity().x, y: self.get_angular_velocity().y };
        return self.get_mass() * self.get_diameter() as f32 * w.length_squared() / 20.0;
    }

    fn get_spin_kinetic_energy( &self ) -> f32 {
        return self.get_mass() * ( self.get_diameter() * self.get_diameter() ) as f32 * 5.0 / 8.0 * self.get_angular_velocity().z * self.get_angular_velocity().z;
    }

    fn apply_friction2( &mut self, distance_moved : f32, delta : f32 ) {
        // Linear friction
        let spin : f32 = self.get_angular_velocity().z;
        if distance_moved > 0.0 {
            let loss : f32 = distance_moved * self.get_friction();
            let ke1 : f32 = self.get_translation_kinetic_energy() + self.get_rotation_kinetic_energy();
            let ke2 : f32 = ke1 - loss;
            if ke2 < 0.1{
                self.set_angular_velocity( Vector3 { x: 0.0, y: 0.0, z: spin } );
            } else {
                let mut new_angular = self.get_angular_velocity() * ( ke2 / ke1).sqrt();
                new_angular.z = spin;
                self.set_angular_velocity( new_angular );
            }
        }

        // Spin friction
        if spin.abs() > 0.0 {
            let mut mult : f32 = 1.0;
            if distance_moved < 1.0 {
                // Approximate sliding
                mult = 10.0;
            }
            let rot_loss : f32 = spin.abs() * mult * self.get_friction() * delta * 35.0;
            let rot_ke : f32 = self.get_spin_kinetic_energy() - rot_loss;
            let mut new_angular = self.get_angular_velocity();
            if rot_ke < 0.0001{
                new_angular.z = 0.0;
            } else {
                new_angular.z = ( 8.0 / 5.0 * rot_ke * self.get_mass() ) / self.get_diameter() as f32 * spin.sign();
            }
            self.set_angular_velocity( new_angular );
        }
    }

    fn portal_entered( &mut self, area : Gd<Area2D> ) {
        godot_print!("ENTERED");

        let new_portal = area.try_cast::<Portal>();

        if new_portal.is_err(){
            godot_warn!( "Detected non-portal as portal" );
            return;
        }
        let new_portal : Gd<Portal> = new_portal.unwrap();

        if self.get_near_portal().is_some() {
            // Can happen when teleported
            self.set_near_portal( Some(new_portal) );
            return;
        }
        //let nm = self.base().get_name();
        //godot_print!( "{nm} entered portal" );

        let t = new_portal.bind().transform_to_other_side( self.get_global_transform() );
        self.get_remote_copty().set_global_transform( t );

        self.run_deferred(  |obj|obj.get_collision_shape().set_disabled( true ) );
        self.run_deferred(  |obj|obj.get_clipped_collision_shape().set_disabled( false ) );

        self.set_near_portal( Some(new_portal) );

        //let visible : bool = self.visual_node.as_ref().unwrap().is_visible();
        self.get_remote_visual().set_visible( true );
    }

    fn portal_exited( &mut self, area : Gd<Area2D> ) {
        godot_print!("EXITED");

        let old_portal = area.try_cast::<Portal>();
        if old_portal.is_err() {
            godot_warn!( "Detected non-portal as portal" );
            return;
        }
        let old_portal : Gd<Portal> = old_portal.unwrap();

        if self.get_near_portal().is_none() {
            // IDK how this could happen
            godot_print!( "Somehow exited portal without near portal being defined" );
            return;
        }

        if old_portal.instance_id() != self.get_near_portal().as_ref().unwrap().instance_id() {
            // Just a teleport. Not actually leaving portal
            return;
        }

        //let nm = self.base().get_name();
        //godot_print!( "{nm} exited portal" );

        self.run_deferred(  |obj|obj.get_collision_shape().set_disabled( false )  );
        self.run_deferred(  |obj|obj.get_clipped_collision_shape().set_disabled( true )  );

        self.set_near_portal( None );

        self.get_remote_visual().set_visible( false );
    }
}


#[derive(GodotClass)]
#[class(no_init)]
pub struct Collider {
    #[var]
    pub velocity : Vector3,
    #[var]
    pub angular_velocity : Vector3,
    #[var]
    pub position : Vector3,
    pub bounciness : f32,
    pub mass : f32,
    pub diameter : f32,
}

#[godot_api]
impl Collider {


    pub fn create4<T: Mobile>( ball : &T ) -> Self {
        Self{
            velocity : ball.get_linear_3d(),
            angular_velocity : ball.get_angular_velocity(),
            position : utils::vec2_to_vec3( &ball.get_global_position() ),
            bounciness : ball.get_bounciness(),
            mass : ball.get_mass(),
            diameter : ball.get_diameter() as f32,
        }
    }

    pub fn create5<T: Mobile>( ball : Gd<T> ) -> Self {
        Self{
            velocity : ball.bind().get_linear_3d(),
            angular_velocity : ball.bind().get_angular_velocity(),
            position : utils::vec2_to_vec3( &ball.bind().get_global_position() ),
            bounciness : ball.bind().get_bounciness(),
            mass : ball.bind().get_mass(),
            diameter : ball.bind().get_diameter() as f32,
        }
    }

    pub fn apply_rotation( &mut self, portal : Gd<Portal> ){
        self.angular_velocity = portal.bind().angular_velocity_to_other_side( &self.angular_velocity );
        self.velocity = portal.bind().velocity_to_other_side_3d( &self.velocity );
    }
}

pub struct Collision {
    position : Vector2,
    normal : Vector2,
    remainder : Vector2,
}
