use godot::prelude::*;
use godot::classes::{ LightOccluder2D, OccluderPolygon2D };
use crate::utils;




#[derive(GodotClass)]
#[class(init, base=LightOccluder2D)]
pub struct VisionOccluderR {

    #[var]
    base_shape : PackedVector2Array,
    #[var]
    base_rect : Rect2,


    shadows : Vec< Gd<LightOccluder2D> >,

    base: Base<LightOccluder2D>
}




#[godot_api]
impl VisionOccluderR {

    pub fn update_base_shape( &mut self, new_shape : PackedVector2Array )  {
        self.base_shape = new_shape;
        self.base_rect = utils::get_polygon_rect( &self.base_shape );
        let mut occluder : Gd<OccluderPolygon2D> = OccluderPolygon2D::new_gd();
        occluder.set_polygon( &self.base_shape );
        self.base_mut().set_occluder_polygon( &occluder );
    }

    fn add_shadow( &mut self ) {
        let mut new : Gd<LightOccluder2D> = LightOccluder2D::new_alloc();
        new.set_occluder_polygon( &OccluderPolygon2D::new_gd() );
        self.base_mut().add_child( &new );
        self.shadows.push( new );
    }

    pub fn set_shapes( &mut self, mut shapes : Array<PackedVector2Array> ) {
        if shapes.is_empty(){
            self.base_mut().hide();
            return;
        }
        self.base_mut().show();

        self.base_mut().get_occluder_polygon().unwrap().set_polygon( &shapes.pop().unwrap() );

        for shadow in &mut self.shadows {
           shadow.hide();
        }

        let mut i : usize = 0;

        for shape in shapes.iter_shared() {
            if i >= self.shadows.len() {
                self.add_shadow();
            }

            self.shadows[i].get_occluder_polygon().unwrap().set_polygon( &shape );
            self.shadows[i].show();
            i += 1;
        }
        return
    }

    pub fn get_base_shape2(&self)->PackedVector2Array{
        return self.base_shape.clone();
    }

    pub fn get_base_rect2( &self) -> Rect2 {
        return self.base_rect.clone();
    }

}

