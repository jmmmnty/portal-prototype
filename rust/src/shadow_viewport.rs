use godot::prelude::*;
use godot::classes::{ Camera2D, CanvasItemMaterial, Geometry2D, ISubViewport, PointLight2D, Polygon2D, SubViewport, GradientTexture2D, Gradient };
use crate::resolution_manager::ResolutionManaterR;
use crate::settings::SettingsManagerR;
use crate::solid_wall::SolidWall;
use crate::utils::transform_polygon;
use crate::{vision_occluder::VisionOccluderR, portal::Portal };
use godot::classes::canvas_item_material::LightMode;
use godot::classes::gradient::InterpolationMode;



#[derive(GodotClass)]
#[class( base=SubViewport)]
pub struct VisionViewport {

    walls : Vec< Gd<VisionOccluderR>>,

    #[var]
    view_node : Gd<Node2D>,
    polygon : Gd<Polygon2D>,

    base: Base<SubViewport>
}


#[godot_api]
impl ISubViewport for VisionViewport {
    fn init( base: Base<SubViewport>) ->Self {
        Self {
            walls : Vec::< Gd<VisionOccluderR> >::new(),
            view_node : Node2D::new_alloc(),
            polygon : Polygon2D::new_alloc(),
            base,
        }
    }

    fn ready( &mut self ){
        let t = self.view_node.clone();
        self.base_mut().add_child( &t );

        let mut cam = Camera2D::new_alloc();
        cam.set_ignore_rotation( false );
        self.view_node.add_child( &cam );

        let mut pl = PointLight2D::new_alloc();
        let mut pl_tex : Gd<GradientTexture2D> = GradientTexture2D::new_gd();
        pl_tex.set_width( 8 );
        pl_tex.set_height( 8 );
        let mut grad : Gd<Gradient> = Gradient::new_gd();
        grad.set_interpolation_mode( InterpolationMode::CONSTANT );
        grad.set_color( 0, Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 });
        pl_tex.set_gradient( &grad );
        pl_tex.set_fill_from( Vector2 { x: 0.5, y: 0.5 }  );

        pl.set_texture( &pl_tex );
        pl.set_texture_scale(250.0); //TODO set these to dispay size

        pl.set_item_cull_mask( 16 );
        pl.set_shadow_enabled(true);
        pl.set_item_shadow_cull_mask(17);
        pl.set_shadow_color( Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 } );

        self.view_node.add_child( &pl );

        self.polygon.set_light_mask( 16 );
        self.polygon.set_visibility_layer( 16 );
        let mut material = CanvasItemMaterial::new_gd();
        material.set_light_mode(LightMode::LIGHT_ONLY);

        self.polygon.set_material( &material );
        let temp2 = self.polygon.clone();
        self.view_node.add_child( &temp2 );
        ResolutionManaterR::singleton().signals().resolution_changed().connect_other( &self.to_gd(), Self::set_view_size );
        SettingsManagerR::singleton().signals().graphics_settings_changed().connect_other( &self.to_gd(), Self::set_graphics );
        self.set_view_size();
    }
}

#[godot_api]
impl VisionViewport {

    fn set_view_size( &mut self) {
        self.polygon.set_polygon( &ResolutionManaterR::singleton().bind().viewport_polygon );
        self.base_mut().set_size( ResolutionManaterR::singleton().bind().internal_resolution  );

    }

    fn set_graphics( &mut self ) {
        self.base_mut().set_msaa_2d( SettingsManagerR::singleton().bind().get_msaa() );
        self.base_mut().set_default_canvas_item_texture_filter( SettingsManagerR::singleton().bind().get_texture_filtering() );
    }

    pub fn add_wall( &mut self, wall : Gd<SolidWall> ) {
        let mut occluder : Gd<VisionOccluderR> = VisionOccluderR::new_alloc();
        let occ_poly = transform_polygon( &wall.bind().get_shadowpoly() , &wall.get_global_transform() );
        occluder.bind_mut().update_base_shape( occ_poly );
        occluder.set_name( &wall.get_name() );
        self.walls.push( occluder.clone() );
        self.base_mut().add_child( &occluder );
    }

    pub fn slice_occluders( &mut self, portals : &Array< Gd<Portal>>, view_rect : Rect2) {
        let mut visible_portals : Array< Gd<Portal>> = Array::<Gd<Portal>>::new();

        for portal in portals.iter_shared() {
            if portal.bind().get_occlusion_polygon2().len() != 0 {
                visible_portals.push( &portal );
            }
        }

        for mut occluder in self.walls.clone() {
            // occluder.base_shape is the original shape of the occluder
            // sliced_shapes are shapes after portal shadow has been removed. Usually just occluder.base_shape
            // remote_shapes are shapes that are seen through portal. Usually empty

            let mut sliced_shapes : Array< PackedVector2Array > = Array::<PackedVector2Array>::new();
            let mut remote_shapes : Array< PackedVector2Array > = Array::<PackedVector2Array>::new();
            sliced_shapes.push( &occluder.bind().get_base_shape2() );

            for portal in visible_portals.iter_shared() {
                let mut portal_rect : Rect2 = portal.bind().get_view_rect();
                portal_rect.position = portal.bind().get_camera_pos();
                let translator : Transform2D = portal.bind().transform_to_other_side( portal.bind().base().get_global_transform() );
                let shadow : PackedVector2Array = transform_polygon( &portal.bind().get_occlusion_polygon2(), &translator );
                if occluder.bind().get_base_rect2().intersects( portal_rect ) {
                    // This wall is visible on other side of the portal
                    // Part of it may need to be taken
                    for shape in Geometry2D::intersect_polygons( &mut Geometry2D::singleton(), &occluder.bind().get_base_shape2(), &shadow ).iter_shared() {
                        remote_shapes.push( &portal.bind().other_side().bind().polygon_to_other_side( shape ) );

                    }

                }
            }

            if occluder.bind().get_base_rect2().intersects( view_rect ) {
                // This wall is visible without portals
                // It may be covered by a portal
                for portal in visible_portals.iter_shared() {
                    let shadow : PackedVector2Array = transform_polygon( &portal.bind().get_occlusion_polygon2(), &portal.bind().base().get_global_transform() );
                    let mut new_shapes = Array::<PackedVector2Array>::new();
                    for shape in sliced_shapes.iter_shared() {
                        let tmp = Geometry2D::clip_polygons( &mut Geometry2D::singleton(), &shape , &shadow );
                        new_shapes.extend_array( &tmp  );
                    }
                    sliced_shapes = new_shapes;
                }

            }

            sliced_shapes.extend_array( &remote_shapes );
            occluder.bind_mut().set_shapes( sliced_shapes )

        }

    }

    pub fn update_camera( &mut self, pos : Vector2, rot : Transform2D ) {
        self.view_node.set_transform( rot );
        self.view_node.set_position( pos );
    }

}
