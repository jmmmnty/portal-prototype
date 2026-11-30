

use godot::prelude::*;
use godot::classes::{ Area2D, AudioListener2D, AudioStream, AudioStreamPlayer, Camera2D, CircleShape2D, CollisionPolygon2D, CollisionShape2D, IStaticBody2D, Input, KinematicCollision2D, Material, Polygon2D, ShaderMaterial, Sprite2D, StaticBody2D, Texture2D };

use crate::{portal::Portal, remote_copy::{RemoteCopy, Orig}, utils, mobile::{Mobile}, settings::SettingsManagerR };
use godot::classes::canvas_item::ClipChildrenMode;

const DEFAULT_FRICTION : f32 = 0.0;
const DEFAULT_BOUNCINESS : f32 = 1.0;
const DEFAULT_MASS : f32 = 1.0;

#[derive(GodotClass)]
#[class( base=StaticBody2D)]
pub struct PlayerBall {
    #[export]
    texture : OnEditor< Gd<Texture2D> >,
    #[export]
    //#[init(val = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 })]
    tint : Color,


    #[export]
    //#[init(val = DEFAULT_FRICTION)]
    friction : f32,
    #[export]
    //#[init(val = DEFAULT_BOUNCINESS)]
    pub bounciness : f32,

    #[export]
    //#[init(val = DEFAULT_MASS)]
    pub mass : f32,

    #[export]
    pub diameter : i32,

    #[var]
    visual_node : Gd<Polygon2D>,
    #[var]
    sprite_node : Gd<Sprite2D>,

    #[var]
    // Full collision shape used when away from portal.
    collision_shape : Gd<CollisionShape2D>,
    #[var]
    // Clipped collision shape used when near portal.
    clipped_collision : Gd<CollisionPolygon2D>,

    #[var]
    portal_proximity : Gd<Area2D>,

    // These two should be immutable.
    #[var]
    /// Polygon that covers the whole visual area of this thing. Should not be modified after creation.
    approx_visuals : PackedVector2Array,
    #[var]
    /// Polygon that approximates the full collision shape. Should not be modified after creation.
    approx_collision : PackedVector2Array,

    // Nodes that are shown on the other side of portal. Siblings to this node.
    #[var]
    remote_copy : Gd<RemoteCopy>,
    #[var]
    remote_visual : Gd<Polygon2D>,
    #[var]
    remote_sprite : Gd<Sprite2D>,
    #[var]
    remote_collider : Gd<CollisionPolygon2D>,

    #[var]
    pub angular_velocity : Vector3, // rad/s
    #[var]
    current_rotation : Quaternion,

    #[var]
    near_portal : Option< Gd<Portal> >,
    #[var]
    portal_side : i32,

    // Area viewed by this object. In local coordinates. Is transformed by position
    #[var]
    view_poly : PackedVector2Array,
    #[var]
    // Shadow of the near portal fro this thing's point of view. In global coordinates
    portal_shadow : PackedVector2Array,

    #[var]
    audio : Gd<AudioStreamPlayer>,

    camera : Gd<Camera2D>,
    #[var]
    pub view_rotation : Transform2D,

    base: Base<StaticBody2D>
}

#[godot_api]
impl IStaticBody2D for PlayerBall {
    fn physics_process(&mut self, delta: f64) {

        let old_pos : Vector2 = self.get_global_position();

        let input = Input::singleton();
        let direction : Vector2 = input.get_vector( "move_left", "move_right", "move_up", "move_down");
        let stop : bool = input.is_action_pressed( "move_stop" );
        let teleported : bool = self.move2( direction, stop, delta);

        if old_pos != self.get_global_position(){
            self.camera.set_transform( self.view_rotation );
            let rotation = self.view_rotation;
            let position = self.get_global_position();
            self.signals().player_moved().emit( position, rotation );
        }

        if teleported {
            //self.other_side.as_mut().unwrap().bind_mut().subview.set_update_mode( UpdateMode::WHEN_VISIBLE );
            //self.subview.set_update_mode( UpdateMode::ALWAYS );
            self.near_portal.as_mut().unwrap().bind_mut().teleported_camera()
        }

        if input.is_action_just_pressed( "test" ) {
            let res = SettingsManagerR::singleton().bind().get_window_size();
            godot_print!( "{res}" );
        }
    }

    fn init( base: Base<StaticBody2D>) ->Self {
        Self {
            texture : OnEditor::default(),
            tint : Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
            friction : DEFAULT_FRICTION,
            bounciness : DEFAULT_BOUNCINESS,
            mass : DEFAULT_MASS,
            diameter : 0,
            visual_node : Polygon2D::new_alloc(),
            sprite_node : Sprite2D::new_alloc(),
            collision_shape : CollisionShape2D::new_alloc(),
            clipped_collision : CollisionPolygon2D::new_alloc(),
            portal_proximity : Area2D::new_alloc(),
            remote_copy : RemoteCopy::new_alloc(),
            remote_visual : Polygon2D::new_alloc(),
            remote_sprite : Sprite2D::new_alloc(),
            remote_collider : CollisionPolygon2D::new_alloc(),
            approx_visuals : PackedVector2Array::new(),
            approx_collision : PackedVector2Array::new(),
            angular_velocity : Vector3::ZERO,
            current_rotation : Quaternion::IDENTITY,
            near_portal : Option::None,
            portal_side : 0,
            view_poly : PackedVector2Array::new(),
            portal_shadow : PackedVector2Array::new(),
            audio : AudioStreamPlayer::new_alloc(),
            camera : Camera2D::new_alloc(),
            view_rotation : Transform2D::IDENTITY,
            base,
        }
    }

    fn ready( &mut self ){
        self.create_nodes();
        let pos : Vector2 = self.base().get_position();

        let rotation : Vector2 = Vector2 { x: pos.x, y: pos.x };
        self.apply_spinning2( rotation, 1.0 );
    }
}

#[godot_api]
impl PlayerBall {
    #[signal]
    pub fn player_moved( new_pos : Vector2, view_rotation : Transform2D );



    #[func]
    // Used to force everything to update to player position without player moving
    pub fn emit_move( &mut self) {
        let pos = self.base().get_global_position();
        let rot = self.view_rotation;
        self.signals().player_moved().emit( pos, rot );
    }


}


impl Mobile for PlayerBall {

    fn create_nodes( &mut self ) {

        self.camera.set_ignore_rotation( false );
        let c = self.camera.clone();
        self.base_mut().add_child( &c );

        let listener : Gd<AudioListener2D> = AudioListener2D::new_alloc();
        self.base_mut().add_child( &listener );

        assert!( self.texture.get_height() == self.texture.get_width(), "Ball texture must be square" );
        self.diameter = self.texture.get_width();
        let radius : f32 = self.diameter as f32 / 2.0;

        self.approx_visuals = utils::UtislR::centered_square_polygon( self.diameter );
        self.view_poly      = utils::UtislR::centered_square_polygon( 1000 ); // TODO shis should be same size as display

        // Create node for visuals
        self.visual_node.set_polygon( &self.approx_visuals );
        self.visual_node.set_clip_children_mode( ClipChildrenMode::ONLY );
        let visual = self.visual_node.clone();
        self.base_mut().add_child( &visual );

        // Sprite
        self.sprite_node.set_texture( self.texture.to_godot() );

        let mat = load::<Material>( "res://materials/ball.tres" ).duplicate_resource();
        self.sprite_node.set_material( &mat );
        let mut mat = self.sprite_node.get_material().unwrap().cast::<ShaderMaterial>();
        mat.set_shader_parameter("tint_color", &self.tint.to_variant() );

        self.visual_node.add_child( &self.sprite_node.clone() );

        // Approx collision
        self.approx_collision = utils::UtislR::circle_polygon( 16, radius );

        self.clipped_collision.set_polygon( &self.approx_collision );
        self.clipped_collision.set_disabled(true);
        let coll = self.clipped_collision.clone();
        self.base_mut().add_child( &coll );

        // Collision
        let mut coll_shape : Gd<CircleShape2D> = CircleShape2D::new_gd();
        coll_shape.set_radius(radius );

        self.collision_shape.set_shape( &coll_shape );
        let coll = self.collision_shape.clone();
        self.base_mut().add_child( &coll );

        // Portal proximity

        let prox = self.portal_proximity.clone();
        self.base_mut().add_child( &prox );
        self.portal_proximity.set_collision_layer( 0 );
        self.portal_proximity.set_collision_mask( 16 );
        self.portal_proximity.set_monitorable(false);

        self.portal_proximity.signals().area_entered().connect_other( &self.to_gd(), Self::portal_entered  );
        self.portal_proximity.signals().area_exited().connect_other( &self.to_gd(), Self::portal_exited  );

        let mut circle : Gd<CircleShape2D> = CircleShape2D::new_gd();
        circle.set_radius( self.diameter as f32 * 1.1 + 20.0 );

        let mut tmp = CollisionShape2D::new_alloc();
        tmp.set_shape(&circle);
        self.portal_proximity.add_child( &tmp );


        // Audio
        let stream = load::<AudioStream>( "res://audio/random_bounce.tres" );
        self.audio.set_stream( &stream );
        let ad = self.audio.clone();
        self.base_mut().add_child( &ad );

        // Create remote copy
        self.remote_copy.bind_mut().original2 = Orig::Player(self.to_gd());

        let coll_mask : u32 = self.base().get_collision_mask();
        let coll_layer : u32 = self.base().get_collision_layer();
        self.remote_copy.set_collision_mask( coll_mask );
        self.remote_copy.set_collision_layer( coll_layer );


        self.remote_visual.hide();
        self.remote_visual.set_clip_children_mode( ClipChildrenMode::ONLY );
        self.remote_copy.add_child( &self.remote_visual );

        self.remote_sprite.set_texture( self.texture.to_godot() );

        let mat = load::<Material>( "res://materials/ball.tres" ).duplicate_resource();
        self.remote_sprite.set_material( &mat );
        let mut mat = self.remote_sprite.get_material().unwrap().cast::<ShaderMaterial>();
        mat.set_shader_parameter("tint_color", &self.tint.to_variant() );

        self.remote_visual.add_child( &self.remote_sprite );

        self.remote_copy.add_child( &self.remote_collider );

        let mut parent = self.base().get_parent().unwrap();
        parent.call_deferred("add_child", &[self.remote_copy.to_variant()]);
    }

    fn get_global_position( &self ) -> Vector2 {
        return self.base().get_position();
    }

    fn set_global_position( &mut self, new_pos : Vector2){
        self.base_mut().set_global_position(new_pos );
    }

    fn get_global_transform( &self ) ->Transform2D {
        return self.base().get_global_transform();
    }

    fn get_rotation( &self ) ->Quaternion {
        return self.current_rotation;
    }

    fn set_rotation( &mut self, rotation : Quaternion ) {
        self.current_rotation = rotation;
    }

    fn get_friction( &self ) -> f32 {
        return self.friction;
    }

    fn get_mass(  &self ) -> f32 {
        return self.mass;
    }

    fn get_bounciness( &self ) -> f32 {
        return self.bounciness;
    }

    fn get_diameter(  &self ) -> i32 {
        return self.diameter;
    }

    fn get_angular_velocity( &self ) -> Vector3 {
        return self.angular_velocity;
    }

    fn set_angular_velocity( &mut self, new_w : Vector3 ) {
        self.angular_velocity = new_w;
    }

    fn get_approx_collision( &self ) -> &PackedVector2Array {
        return &self.approx_collision;
    }

    fn set_approx_collision( &mut self, new_shape : &PackedVector2Array ) {
        self.clipped_collision.set_polygon( &new_shape );
    }

    fn get_approx_visuals( &self ) -> &PackedVector2Array {
        return &self.approx_visuals;
    }

    fn get_remote_copty( &self ) -> Gd<RemoteCopy>{
        return self.remote_copy.clone();
    }

    fn set_approx_visuals( &mut self, new_shape : &PackedVector2Array ){
        self.visual_node.set_polygon( new_shape );
    }

    fn get_remote_collider( &self ) -> Gd<CollisionPolygon2D>{
        return self.remote_collider.clone();
    }

    fn get_near_portal( &self ) ->Option<Gd<Portal>> {
        return self.near_portal.clone();
    }

    fn set_near_portal( &mut self, new_portal : Option<Gd<Portal>> ){
        self.near_portal = new_portal;
    }

    fn get_portal_shadow( &self ) ->&PackedVector2Array {
        return &self.portal_shadow;
    }

    fn set_portal_shadow( &mut self, new_shadow : PackedVector2Array ) {
        self.portal_shadow = new_shadow;
    }

    fn get_view_poly( &self ) -> &PackedVector2Array {
        return &self.view_poly;
    }

    fn get_view_rotation( &self ) ->Transform2D{
        return self.view_rotation;
    }

    fn set_view_rotation( &mut self, new_rotation : Transform2D ){
        self.view_rotation = new_rotation;
    }

    fn get_collision_shape( &mut self) -> Gd<CollisionShape2D> {
        return self.collision_shape.clone();
    }

    fn get_clipped_collision_shape( &mut self) -> Gd<CollisionPolygon2D> {
        return self.clipped_collision.clone();
    }

    fn get_remote_visual( &mut self ) -> Gd<Polygon2D> {
        return self.remote_visual.clone();
    }


    fn move_and_collide( &mut self, motion : Vector2 ) -> Option<Gd<KinematicCollision2D>> {
        return self.base_mut().move_and_collide( motion );
    }

    fn apply_rotation2( &mut self ){
        let mut mat = self.remote_sprite.get_material().unwrap().cast::<ShaderMaterial>();
        mat.set_shader_parameter("quaternion", &self.current_rotation.to_variant());

        let mut mat = self.sprite_node.get_material().unwrap().cast::<ShaderMaterial>();
        mat.set_shader_parameter("quaternion", &self.current_rotation.to_variant());
    }





    fn on_collision_audio( &mut self, _pos : Vector2, instensity : f32 ) {
        if instensity < 20.0{
            //godot_print!( "quiet {instensity}");
            return
        }
        //godot_print!( "AUDIO");
        self.audio.play()
    }

}
