use godot::prelude::*;
use godot::classes::{ Camera2D, ISubViewportContainer, Polygon2D, ResourceLoader, Shader, ShaderMaterial, SubViewport, SubViewportContainer };
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::viewport::DefaultCanvasItemTextureFilter;
use crate::resolution_manager::ResolutionManaterR;
use crate::settings::SettingsManagerR;

#[derive(GodotClass)]
#[class( base=SubViewportContainer)]
pub struct OverlayContainer {

    projections : Vec< Gd<Polygon2D>>,
    last_pos : Vector2, // Previous player position when portals were sorted
    #[var]
    subviewport : Gd<SubViewport>,

    #[var]
    view_node : Gd<Node2D>,

    #[export]
    shadow_viewport : OnEditor< Gd<SubViewport> >,
    polygon : Gd<Polygon2D>, // View from shadow viewport is projected here


    base: Base<SubViewportContainer>
}

#[godot_api]
impl ISubViewportContainer for OverlayContainer {
    fn init( base: Base<SubViewportContainer>) ->Self {
        Self {
            subviewport : SubViewport::new_alloc(),
            projections : Vec::< Gd<Polygon2D> >::new(),
            last_pos : Vector2::ZERO,
            view_node : Node2D::new_alloc(),
            shadow_viewport : OnEditor::default(),
            polygon : Polygon2D::new_alloc(),
            base,
        }
    }

    fn ready( &mut self ){
        self.subviewport.set_update_mode( UpdateMode::WHEN_VISIBLE ); // TODO see if this is needed
        self.subviewport.set_disable_3d( true );
        self.subviewport.set_transparent_background( true );
        self.subviewport.set_handle_input_locally( false );
        self.subviewport.set_snap_2d_transforms_to_pixel( true );
        self.subviewport.set_snap_2d_vertices_to_pixel( true );
        self.subviewport.set_default_canvas_item_texture_filter( DefaultCanvasItemTextureFilter::NEAREST );

        let tv = self.subviewport.clone();
        self.base_mut().add_child( &tv );

        self.view_node.set_y_sort_enabled(true);
        self.view_node.set_z_index(4000); // Shadows should be drawn over everything else.
        let t = self.view_node.clone();
        self.subviewport.add_child( &t );

        let mut cam = Camera2D::new_alloc();
        cam.set_ignore_rotation( false );
        self.view_node.add_child( &cam );

        let tx = self.shadow_viewport.get_texture().unwrap();
        self.polygon.set_texture( &tx );
        let shader = ResourceLoader::singleton()
            .load("res://shader/shadow_overlay.gdshader")
            .unwrap()
            .cast::<Shader>();
        let mut material = ShaderMaterial::new_gd();
        material.set_shader( &shader );

        self.polygon.set_material( &material );
        let temp2 = self.polygon.clone();
        self.view_node.add_child( &temp2 );
        self.base_mut().set_stretch(true);
        ResolutionManaterR::singleton().signals().resolution_changed().connect_other( &self.to_gd(), Self::set_view_size2 );
        SettingsManagerR::singleton().signals().graphics_settings_changed().connect_other( &self.to_gd(), Self::set_graphics );
        self.set_view_size2();
    }
}


#[godot_api]
impl OverlayContainer {

    fn set_view_size2( &mut self) {
        self.polygon.set_polygon( &ResolutionManaterR::singleton().bind().viewport_polygon );
        self.polygon.set_texture_offset( ResolutionManaterR::singleton().bind().internal_resolution.to_vector2() / 2.0 );

        self.base_mut().set_stretch_shrink( ResolutionManaterR::singleton().bind().multiplier );
        let scale : Vector2 = Vector2::ONE * ResolutionManaterR::singleton().bind().scale;
        self.base_mut().set_scale( scale );
        self.base_mut().set_position( ResolutionManaterR::singleton().bind().vieweport_offset.to_vector2() );
        self.base_mut().set_size( ResolutionManaterR::singleton().bind().viewport_resolution.to_vector2() );
    }

    pub fn add_projection( &mut self, projection : Gd<Polygon2D> ) {
        self.projections.push( projection.clone() );
        self.subviewport.add_child( &projection );
    }

    pub fn sort_projections( &mut self, pos : Vector2, _rot : Transform2D) {

        if self.last_pos.distance_squared_to(pos) < 100.0 {
            // Probably does not need resorting after small move
            return;
        }
        self.last_pos = pos;


        let mut distances: Vec<f32> = self.projections
            .iter()
            .map(|node| node.get_global_position().distance_squared_to(pos))
            .collect();

        let treshold_dist : f32 = 1000.0 * 1000.0; // Sorting does not matter for nodes beyond view distance

        // Insertion sort is perhaps faster since the nodes are almost always already in order
        for i in 1..self.projections.len() {
            let dist = distances[i];

            if dist.is_nan() {
                continue;
            }
            if dist > treshold_dist {
                continue;
            }

            let mut j = i;

            while j > 0 && dist > distances[j - 1] {
                distances[j] = distances[j - 1];
                self.projections.swap(j, j - 1);
                j -= 1;
            }

            distances[j] = dist;
        }


        // Sort the nodes from furthest away to closest
        // self.projections.sort_unstable_by(|a, b| {
        //     let a_pos = a.get_global_position();
        //     let b_pos = b.get_global_position();
        //
        //     let a_dist = a_pos.distance_squared_to(pos);
        //     let b_dist = b_pos.distance_squared_to(pos);
        //
        //     b_dist.total_cmp(&a_dist)
        // });

        // Set z-index. Closest should have largest index
        for (i, node) in self.projections.iter_mut().enumerate() {
            node.set_z_index(i as i32);
        }
    }


    pub fn set_view( &mut self, pos : Vector2, rot : Transform2D ) {
        self.view_node.set_transform( rot );
        self.view_node.set_position( pos );
    }

    fn set_graphics( &mut self ) {
        self.subviewport.set_msaa_2d( SettingsManagerR::singleton().bind().get_msaa() );
        self.subviewport.set_default_canvas_item_texture_filter( SettingsManagerR::singleton().bind().get_texture_filtering() );
    }

}
